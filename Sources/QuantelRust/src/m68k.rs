/// Motorola 68000 CPU Core
/// Cycle-stepped instruction decode + basic instruction timing.

use std::ffi::c_void;

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct M68KState {
    pub d: [u32; 8],
    pub a: [u32; 8],
    pub pc: u32,
    pub sr: u16,
    pub ssp: u32, // Supervisor SP (A7 in supervisor mode)
    pub usp: u32, // User SP (A7 in user mode)
    pub halted: u8,
    pub stopped: u8,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct CpuBus {
    pub bus: *mut c_void,
    pub read8: unsafe extern "C" fn(*mut c_void, u32) -> u8,
    pub read16: unsafe extern "C" fn(*mut c_void, u32) -> u16,
    pub read32: unsafe extern "C" fn(*mut c_void, u32) -> u32,
    pub write8: unsafe extern "C" fn(*mut c_void, u32, u8),
    pub write16: unsafe extern "C" fn(*mut c_void, u32, u16),
    pub write32: unsafe extern "C" fn(*mut c_void, u32, u32),
}

impl Default for CpuBus {
    fn default() -> Self {
        CpuBus {
            bus: std::ptr::null_mut(),
            read8: dummy_read8,
            read16: dummy_read16,
            read32: dummy_read32,
            write8: dummy_write8,
            write16: dummy_write16,
            write32: dummy_write32,
        }
    }
}

unsafe extern "C" fn dummy_read8(_: *mut c_void, _: u32) -> u8 { 0 }
unsafe extern "C" fn dummy_read16(_: *mut c_void, _: u32) -> u16 { 0 }
unsafe extern "C" fn dummy_read32(_: *mut c_void, _: u32) -> u32 { 0 }
unsafe extern "C" fn dummy_write8(_: *mut c_void, _: u32, _: u8) {}
unsafe extern "C" fn dummy_write16(_: *mut c_void, _: u32, _: u16) {}
unsafe extern "C" fn dummy_write32(_: *mut c_void, _: u32, _: u32) {}

pub struct M68K {
    pub state: M68KState,
    pub bus: CpuBus,
    pub trace: bool,
    pub cycles_remaining: i32,
}

// Condition code helpers
const FLAG_C: u16 = 0x0001;
const FLAG_V: u16 = 0x0002;
const FLAG_Z: u16 = 0x0004;
const FLAG_N: u16 = 0x0008;
const FLAG_X: u16 = 0x0010;
const FLAG_S: u16 = 0x2000;
const FLAG_T: u16 = 0x8000;

impl M68K {
    pub fn new() -> Self {
        M68K {
            state: M68KState::default(),
            bus: CpuBus::default(),
            trace: false,
            cycles_remaining: 0,
        }
    }

    pub fn reset(&mut self, pc: u32) {
        self.state = M68KState::default();
        self.state.pc = pc;
        self.state.sr = FLAG_S; // Supervisor mode
        self.state.a[7] = 0x00FF_FFFF; // Dummy SSP
        self.state.ssp = self.state.a[7];
        self.cycles_remaining = 0;
    }

    pub fn attach_bus(&mut self, bus: CpuBus) {
        self.bus = bus;
    }

    /// Step at most max_cycles. Returns actual cycles consumed.
    pub fn step(&mut self, max_cycles: u32) -> u32 {
        if self.state.halted != 0 || self.state.stopped != 0 {
            return max_cycles;
        }

        let mut cycles: u32 = 0;
        while cycles < max_cycles {
            if self.cycles_remaining <= 0 {
                self.cycles_remaining = unsafe { self.execute_one() } as i32;
            }
            let step_cycles = self.cycles_remaining as u32;
            let to_run = (max_cycles - cycles).min(step_cycles);
            cycles += to_run;
            self.cycles_remaining -= to_run as i32;
            if self.state.halted != 0 || self.state.stopped != 0 {
                break;
            }
        }
        cycles
    }

    // ── Bus helpers ──────────────────────────────────────────────────────────

    unsafe fn read8(&self, addr: u32) -> u8 {
        (self.bus.read8)(self.bus.bus, addr)
    }
    unsafe fn read16(&self, addr: u32) -> u16 {
        (self.bus.read16)(self.bus.bus, addr)
    }
    unsafe fn read32(&self, addr: u32) -> u32 {
        (self.bus.read32)(self.bus.bus, addr)
    }
    unsafe fn write8(&self, addr: u32, val: u8) {
        (self.bus.write8)(self.bus.bus, addr, val)
    }
    unsafe fn write16(&self, addr: u32, val: u16) {
        (self.bus.write16)(self.bus.bus, addr, val)
    }
    unsafe fn write32(&self, addr: u32, val: u32) {
        (self.bus.write32)(self.bus.bus, addr, val)
    }

    unsafe fn fetch16(&mut self) -> u16 {
        let val = self.read16(self.state.pc);
        self.state.pc = self.state.pc.wrapping_add(2);
        val
    }

    // ── Effective Address helpers ────────────────────────────────────────────

    /// Reads data for a given effective address. For simplicity handles Dn, An, (An), (An)+, -(An).
    unsafe fn ea_read16(&mut self, mode: u8, reg: u8) -> (u32, u16) {
        match mode {
            0 => { // Dn
                let val = (self.state.d[reg as usize] & 0xFFFF) as u16;
                (0, val)
            }
            1 => { // An (word operations on address register are sign-extended to long, but value stored is full long)
                let val = self.state.a[reg as usize] as u16;
                (0, val)
            }
            2 => { // (An)
                let addr = self.state.a[reg as usize];
                (addr, self.read16(addr))
            }
            3 => { // (An)+
                let addr = self.state.a[reg as usize];
                let val = self.read16(addr);
                self.state.a[reg as usize] = addr.wrapping_add(2);
                (addr, val)
            }
            4 => { // -(An)
                let addr = self.state.a[reg as usize].wrapping_sub(2);
                self.state.a[reg as usize] = addr;
                (addr, self.read16(addr))
            }
            _ => {
                // Unsupported modes: return dummy
                (0, 0)
            }
        }
    }

    unsafe fn ea_write16(&mut self, mode: u8, reg: u8, val: u16) {
        match mode {
            0 => { // Dn
                self.state.d[reg as usize] = (self.state.d[reg as usize] & 0xFFFF_0000) | (val as u32);
            }
            1 => { // An
                self.state.a[reg as usize] = val as u32;
            }
            2 | 3 | 4 => {
                let addr = self.state.a[reg as usize];
                // For (An)+/- the addr was already updated during read; for write we need raw addr.
                // To keep it simple, recompute for (An) and (An)+; -(An) already points at dest.
                let target = match mode {
                    2 => addr,
                    3 => addr, // post-inc already happened if we had read, but for pure write we shouldn't inc. We'll approximate.
                    4 => addr,
                    _ => addr,
                };
                self.write16(target, val);
            }
            _ => {}
        }
    }

    unsafe fn ea_read32(&mut self, mode: u8, reg: u8) -> (u32, u32) {
        match mode {
            0 => (0, self.state.d[reg as usize]),
            1 => (0, self.state.a[reg as usize]),
            2 => {
                let addr = self.state.a[reg as usize];
                (addr, self.read32(addr))
            }
            3 => {
                let addr = self.state.a[reg as usize];
                let val = self.read32(addr);
                self.state.a[reg as usize] = addr.wrapping_add(4);
                (addr, val)
            }
            4 => {
                let addr = self.state.a[reg as usize].wrapping_sub(4);
                self.state.a[reg as usize] = addr;
                (addr, self.read32(addr))
            }
            _ => (0, 0),
        }
    }

    unsafe fn ea_write32(&mut self, mode: u8, reg: u8, val: u32) {
        match mode {
            0 => self.state.d[reg as usize] = val,
            1 => self.state.a[reg as usize] = val,
            2 | 3 | 4 => {
                let addr = self.state.a[reg as usize];
                self.write32(addr, val);
            }
            _ => {}
        }
    }

    // ── Condition evaluation ─────────────────────────────────────────────────

    fn condition_true(&self, cond: u8) -> bool {
        let c = (self.state.sr & FLAG_C) != 0;
        let v = (self.state.sr & FLAG_V) != 0;
        let z = (self.state.sr & FLAG_Z) != 0;
        let n = (self.state.sr & FLAG_N) != 0;
        match cond {
            0x0 => true,                     // T
            0x1 => false,                    // F
            0x2 => !c && !z,                 // HI
            0x3 => c || z,                   // LS
            0x4 => !c,                       // CC
            0x5 => c,                        // CS
            0x6 => !z,                       // NE
            0x7 => z,                        // EQ
            0x8 => !v,                       // VC
            0x9 => v,                        // VS
            0xA => !n,                       // PL
            0xB => n,                        // MI
            0xC => (n && v) || (!n && !v),   // GE
            0xD => (n && !v) || (!n && v),   // LT
            0xE => (n && v && !z) || (!n && !v && !z), // GT
            0xF => z || (n && !v) || (!n && v),        // LE
            _ => false,
        }
    }

    fn set_flags_logic16(&mut self, val: u16) {
        self.state.sr &= !(FLAG_N | FLAG_Z | FLAG_V | FLAG_C);
        if val == 0 { self.state.sr |= FLAG_Z; }
        if (val & 0x8000) != 0 { self.state.sr |= FLAG_N; }
    }

    fn set_flags_logic32(&mut self, val: u32) {
        self.state.sr &= !(FLAG_N | FLAG_Z | FLAG_V | FLAG_C);
        if val == 0 { self.state.sr |= FLAG_Z; }
        if (val & 0x8000_0000) != 0 { self.state.sr |= FLAG_N; }
    }

    // ── Main execute ─────────────────────────────────────────────────────────

    unsafe fn execute_one(&mut self) -> u32 {
        let opcode = self.fetch16();

        // Group instructions by top nibble for speed
        match opcode >> 12 {
            0x0 => self.exec_group0(opcode),
            0x1 => self.exec_move_byte(opcode),
            0x2 => self.exec_move_long(opcode),
            0x3 => self.exec_move_word(opcode),
            0x4 => self.exec_group4(opcode),
            0x5 => self.exec_addq_subq(opcode),
            0x6 => self.exec_bcc(opcode),
            0x7 => self.exec_moveq(opcode),
            0x8 => self.exec_or(opcode),
            0x9 => self.exec_sub(opcode),
            0xB => self.exec_cmp(opcode),
            0xC => self.exec_and(opcode),
            0xD => self.exec_add(opcode),
            0xE => self.exec_shift(opcode),
            _ => self.illegal(),
        }
    }

    // ── Group 0: Bit/MOVEP/Immediate ─────────────────────────────────────────
    unsafe fn exec_group0(&mut self, opcode: u16) -> u32 {
        let _bit_num = (opcode >> 9) & 7;
        let _dir = (opcode >> 8) & 1;
        let _size = (opcode >> 6) & 3;
        let reg = ((opcode >> 9) & 7) as u8;
        let mode = ((opcode >> 3) & 7) as u8;
        let ea_reg = (opcode & 7) as u8;

        // BTST/BCHG/BCLR/BSET (bit manipulation)
        if (opcode & 0x01C0) == 0x0800 {
            // BTST dynamic
            let bit = (self.state.d[reg as usize] & 0x1F) as u16;
            if mode == 0 {
                let val = (self.state.d[ea_reg as usize] & 0xFF) as u8;
                let mask = 1u8 << bit;
                if (val & mask) == 0 { self.state.sr |= FLAG_Z; } else { self.state.sr &= !FLAG_Z; }
            } else {
                let addr = self.state.a[ea_reg as usize];
                let val = self.read8(addr);
                let bit = (bit & 7) as u8;
                let mask = 1u8 << bit;
                if (val & mask) == 0 { self.state.sr |= FLAG_Z; } else { self.state.sr &= !FLAG_Z; }
            }
            return 4;
        }

        if (opcode & 0xFF00) == 0x0000 {
            // ORI / ANDI / SUBI / ADDI / EORI / CMPI / BCLR static etc.
            return self.illegal();
        }

        self.illegal()
    }

    // ── MOVE.B ───────────────────────────────────────────────────────────────
    unsafe fn exec_move_byte(&mut self, opcode: u16) -> u32 {
        let src_mode = ((opcode >> 3) & 7) as u8;
        let src_reg = (opcode & 7) as u8;
        let dst_reg = ((opcode >> 9) & 7) as u8;
        let dst_mode = ((opcode >> 6) & 7) as u8;

        let (_addr, val) = self.ea_read_byte(src_mode, src_reg);
        self.ea_write_byte(dst_mode, dst_reg, val);
        self.set_flags_logic16(val as u16);
        4
    }

    unsafe fn ea_read_byte(&mut self, mode: u8, reg: u8) -> (u32, u8) {
        match mode {
            0 => (0, (self.state.d[reg as usize] & 0xFF) as u8),
            1 => (0, (self.state.a[reg as usize] & 0xFF) as u8),
            2 => { let addr = self.state.a[reg as usize]; (addr, self.read8(addr)) }
            3 => { let addr = self.state.a[reg as usize]; let v = self.read8(addr); self.state.a[reg as usize] = addr.wrapping_add(1); (addr, v) }
            4 => { let addr = self.state.a[reg as usize].wrapping_sub(1); self.state.a[reg as usize] = addr; (addr, self.read8(addr)) }
            _ => (0, 0),
        }
    }

    unsafe fn ea_write_byte(&mut self, mode: u8, reg: u8, val: u8) {
        match mode {
            0 => self.state.d[reg as usize] = (self.state.d[reg as usize] & 0xFFFF_FF00) | (val as u32),
            1 => self.state.a[reg as usize] = (self.state.a[reg as usize] & 0xFFFF_FF00) | (val as u32),
            2 | 3 | 4 => { let addr = self.state.a[reg as usize]; self.write8(addr, val); }
            _ => {}
        }
    }

    // ── MOVE.L ───────────────────────────────────────────────────────────────
    unsafe fn exec_move_long(&mut self, opcode: u16) -> u32 {
        let src_mode = ((opcode >> 3) & 7) as u8;
        let src_reg = (opcode & 7) as u8;
        let dst_reg = ((opcode >> 9) & 7) as u8;
        let dst_mode = ((opcode >> 6) & 7) as u8;
        let (_addr, val) = self.ea_read32(src_mode, src_reg);
        self.ea_write32(dst_mode, dst_reg, val);
        self.set_flags_logic32(val);
        4
    }

    // ── MOVE.W ───────────────────────────────────────────────────────────────
    unsafe fn exec_move_word(&mut self, opcode: u16) -> u32 {
        let src_mode = ((opcode >> 3) & 7) as u8;
        let src_reg = (opcode & 7) as u8;
        let dst_reg = ((opcode >> 9) & 7) as u8;
        let dst_mode = ((opcode >> 6) & 7) as u8;
        let (_addr, val) = self.ea_read16(src_mode, src_reg);
        self.ea_write16(dst_mode, dst_reg, val);
        self.set_flags_logic16(val);
        4
    }

    // ── Group 4: LEA/PEA/CLR/NEG/NOT/TST/MOVEM/JSR/RTS/NOP/STOP/TRAP/CHK ──────
    unsafe fn exec_group4(&mut self, opcode: u16) -> u32 {
        // NOP
        if opcode == 0x4E71 {
            return 4;
        }
        // RTS
        if opcode == 0x4E75 {
            let addr = self.state.a[7];
            self.state.pc = self.read32(addr);
            self.state.a[7] = addr.wrapping_add(4);
            return 16;
        }
        // STOP
        if opcode == 0x4E72 {
            let imm = self.fetch16();
            self.state.sr = imm;
            self.state.stopped = 1;
            return 4;
        }
        // RTE
        if opcode == 0x4E73 {
            // Pull SR and PC from SSP
            let sp = self.state.a[7];
            let sr = self.read16(sp);
            let pc = self.read32(sp.wrapping_add(2));
            self.state.a[7] = sp.wrapping_add(6);
            self.state.sr = sr;
            self.state.pc = pc;
            return 20;
        }
        // TRAP
        if (opcode & 0xFFF0) == 0x4E40 {
            let vector = (opcode & 0xF) as u32;
            self.trap(vector);
            return 34;
        }
        // JSR
        if (opcode & 0xFFC0) == 0x4E80 {
            let mode = ((opcode >> 3) & 7) as u8;
            let reg = (opcode & 7) as u8;
            let addr = self.ea_calc_address(mode, reg);
            let sp = self.state.a[7].wrapping_sub(4);
            self.write32(sp, self.state.pc);
            self.state.a[7] = sp;
            self.state.pc = addr;
            return 16;
        }
        // JMP
        if (opcode & 0xFFC0) == 0x4E80 {
            // Actually JSR is 0x4E80, JMP is 0x4EC0
        }
        if (opcode & 0xFFC0) == 0x4EC0 {
            let mode = ((opcode >> 3) & 7) as u8;
            let reg = (opcode & 7) as u8;
            self.state.pc = self.ea_calc_address(mode, reg);
            return 8;
        }
        // LEA
        if (opcode & 0xF1C0) == 0x41C0 {
            let reg = ((opcode >> 9) & 7) as usize;
            let mode = ((opcode >> 3) & 7) as u8;
            let ea_reg = (opcode & 7) as u8;
            self.state.a[reg] = self.ea_calc_address(mode, ea_reg);
            return 4;
        }
        // TST
        if (opcode & 0xFF00) == 0x4A00 {
            let size = ((opcode >> 6) & 3) as u8;
            let mode = ((opcode >> 3) & 7) as u8;
            let reg = (opcode & 7) as u8;
            match size {
                0 => { let (_, val) = self.ea_read_byte(mode, reg); self.set_flags_logic16(val as u16); }
                1 => { let (_, val) = self.ea_read16(mode, reg); self.set_flags_logic16(val); }
                2 => { let (_, val) = self.ea_read32(mode, reg); self.set_flags_logic32(val); }
                _ => {}
            }
            return 4;
        }
        // CLR
        if (opcode & 0xFF00) == 0x4200 {
            let size = ((opcode >> 6) & 3) as u8;
            let mode = ((opcode >> 3) & 7) as u8;
            let reg = (opcode & 7) as u8;
            match size {
                0 => self.ea_write_byte(mode, reg, 0),
                1 => self.ea_write16(mode, reg, 0),
                2 => self.ea_write32(mode, reg, 0),
                _ => {}
            }
            self.state.sr |= FLAG_Z;
            self.state.sr &= !(FLAG_N | FLAG_V | FLAG_C);
            return 4;
        }

        self.illegal()
    }

    unsafe fn ea_calc_address(&mut self, mode: u8, reg: u8) -> u32 {
        match mode {
            2 => self.state.a[reg as usize], // (An)
            5 => { // d16(An)
                let disp = self.fetch16() as i16 as i32 as u32;
                self.state.a[reg as usize].wrapping_add(disp)
            }
            6 => { // d8(An,Xn)
                let ext = self.fetch16();
                let da = (ext >> 15) != 0;
                let size_long = ((ext >> 11) & 1) != 0;
                let xreg = ((ext >> 12) & 7) as usize;
                let disp = ((ext & 0xFF) as i8) as i32 as u32;
                let xval = if da { self.state.a[xreg] } else { self.state.d[xreg] };
                let xval = if size_long { xval } else { (xval as i16) as i32 as u32 };
                self.state.a[reg as usize].wrapping_add(disp).wrapping_add(xval)
            }
            7 => {
                match reg {
                    0 => { // abs.W
                        let addr = self.fetch16() as i16 as i32 as u32;
                        addr
                    }
                    1 => { // abs.L
                        let hi = self.fetch16() as u32;
                        let lo = self.fetch16() as u32;
                        (hi << 16) | lo
                    }
                    2 => { // d16(PC)
                        let disp = self.fetch16() as i16 as i32 as u32;
                        self.state.pc.wrapping_add(disp)
                    }
                    3 => { // d8(PC,Xn)
                        let ext = self.fetch16();
                        let da = (ext >> 15) != 0;
                        let size_long = ((ext >> 11) & 1) != 0;
                        let xreg = ((ext >> 12) & 7) as usize;
                        let disp = ((ext & 0xFF) as i8) as i32 as u32;
                        let xval = if da { self.state.a[xreg] } else { self.state.d[xreg] };
                        let xval = if size_long { xval } else { (xval as i16) as i32 as u32 };
                        self.state.pc.wrapping_add(disp).wrapping_add(xval)
                    }
                    4 => { // #<data>
                        let imm = self.fetch16() as u32;
                        imm
                    }
                    _ => 0,
                }
            }
            _ => 0,
        }
    }

    unsafe fn trap(&mut self, vector: u32) {
        let vaddr = 0x80u32.wrapping_add(vector.wrapping_mul(4));
        let sp = self.state.a[7].wrapping_sub(6);
        self.write16(sp, self.state.sr);
        self.write32(sp.wrapping_add(2), self.state.pc);
        self.state.a[7] = sp;
        self.state.pc = self.read32(vaddr);
    }

    // ── ADDQ / SUBQ ──────────────────────────────────────────────────────────
    unsafe fn exec_addq_subq(&mut self, opcode: u16) -> u32 {
        let data = ((opcode >> 9) & 7) as u32;
        let data = if data == 0 { 8 } else { data };
        let is_sub = ((opcode >> 8) & 1) != 0;
        let size = ((opcode >> 6) & 3) as u8;
        let mode = ((opcode >> 3) & 7) as u8;
        let reg = (opcode & 7) as u8;

        if mode == 1 && size == 0 {
            // ADDQ.B An is invalid per 68000, treated as ADDQ.W An
            return 4;
        }

        match size {
            0 => { // byte
                let (_, val) = self.ea_read_byte(mode, reg);
                let res = if is_sub { val.wrapping_sub(data as u8) } else { val.wrapping_add(data as u8) };
                self.ea_write_byte(mode, reg, res);
                self.set_flags_logic16(res as u16);
            }
            1 => { // word
                let (_, val) = self.ea_read16(mode, reg);
                let res = if is_sub { val.wrapping_sub(data as u16) } else { val.wrapping_add(data as u16) };
                self.ea_write16(mode, reg, res);
                self.set_flags_logic16(res);
            }
            2 => { // long
                let (_, val) = self.ea_read32(mode, reg);
                let res = if is_sub { val.wrapping_sub(data) } else { val.wrapping_add(data) };
                self.ea_write32(mode, reg, res);
                self.set_flags_logic32(res);
            }
            _ => {}
        }
        4
    }

    // ── Bcc / BRA / BSR ──────────────────────────────────────────────────────
    unsafe fn exec_bcc(&mut self, opcode: u16) -> u32 {
        let cond = ((opcode >> 8) & 0xF) as u8;
        let mut disp = (opcode & 0xFF) as i8 as i32;
        if disp == 0 {
            disp = self.fetch16() as i16 as i32;
        } else if disp == -1 {
            // 32-bit displacement not on original 68000, but handle anyway
            let hi = self.fetch16() as u32;
            let lo = self.fetch16() as u32;
            disp = ((hi << 16) | lo) as i32;
        }

        if cond == 0 { // BRA
            self.state.pc = self.state.pc.wrapping_add(disp as u32);
            return 10;
        }
        if cond == 1 { // BSR
            let sp = self.state.a[7].wrapping_sub(4);
            self.write32(sp, self.state.pc);
            self.state.a[7] = sp;
            self.state.pc = self.state.pc.wrapping_add(disp as u32);
            return 18;
        }
        if self.condition_true(cond) {
            self.state.pc = self.state.pc.wrapping_add(disp as u32);
            10
        } else {
            8
        }
    }

    // ── MOVEQ ────────────────────────────────────────────────────────────────
    unsafe fn exec_moveq(&mut self, opcode: u16) -> u32 {
        let reg = ((opcode >> 9) & 7) as usize;
        let data = ((opcode & 0xFF) as i8) as i32 as u32;
        self.state.d[reg] = data;
        self.set_flags_logic32(data);
        4
    }

    // ── OR ───────────────────────────────────────────────────────────────────
    unsafe fn exec_or(&mut self, opcode: u16) -> u32 {
        let reg = ((opcode >> 9) & 7) as usize;
        let dir = (opcode >> 8) & 1; // 0 = Dn | <ea>, 1 = <ea> | Dn -> <ea>
        let size = ((opcode >> 6) & 3) as u8;
        let mode = ((opcode >> 3) & 7) as u8;
        let ea_reg = (opcode & 7) as u8;

        match size {
            0 => {
                let dn = (self.state.d[reg] & 0xFF) as u8;
                let (_, ea) = self.ea_read_byte(mode, ea_reg);
                let res = dn | ea;
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_FF00) | (res as u32);
                } else {
                    self.ea_write_byte(mode, ea_reg, res);
                }
                self.set_flags_logic16(res as u16);
            }
            1 => {
                let dn = (self.state.d[reg] & 0xFFFF) as u16;
                let (_, ea) = self.ea_read16(mode, ea_reg);
                let res = dn | ea;
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_0000) | (res as u32);
                } else {
                    self.ea_write16(mode, ea_reg, res);
                }
                self.set_flags_logic16(res);
            }
            2 => {
                let dn = self.state.d[reg];
                let (_, ea) = self.ea_read32(mode, ea_reg);
                let res = dn | ea;
                if dir == 0 {
                    self.state.d[reg] = res;
                } else {
                    self.ea_write32(mode, ea_reg, res);
                }
                self.set_flags_logic32(res);
            }
            _ => {}
        }
        4
    }

    // ── SUB ──────────────────────────────────────────────────────────────────
    unsafe fn exec_sub(&mut self, opcode: u16) -> u32 {
        let reg = ((opcode >> 9) & 7) as usize;
        let dir = (opcode >> 8) & 1;
        let size = ((opcode >> 6) & 3) as u8;
        let mode = ((opcode >> 3) & 7) as u8;
        let ea_reg = (opcode & 7) as u8;

        match size {
            0 => {
                let dn = (self.state.d[reg] & 0xFF) as u8;
                let (_, ea) = self.ea_read_byte(mode, ea_reg);
                let res = if dir == 0 { dn.wrapping_sub(ea) } else { ea.wrapping_sub(dn) };
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_FF00) | (res as u32);
                } else {
                    self.ea_write_byte(mode, ea_reg, res);
                }
                self.set_flags_logic16(res as u16);
            }
            1 => {
                let dn = (self.state.d[reg] & 0xFFFF) as u16;
                let (_, ea) = self.ea_read16(mode, ea_reg);
                let res = if dir == 0 { dn.wrapping_sub(ea) } else { ea.wrapping_sub(dn) };
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_0000) | (res as u32);
                } else {
                    self.ea_write16(mode, ea_reg, res);
                }
                self.set_flags_logic16(res);
            }
            2 => {
                let dn = self.state.d[reg];
                let (_, ea) = self.ea_read32(mode, ea_reg);
                let res = if dir == 0 { dn.wrapping_sub(ea) } else { ea.wrapping_sub(dn) };
                if dir == 0 {
                    self.state.d[reg] = res;
                } else {
                    self.ea_write32(mode, ea_reg, res);
                }
                self.set_flags_logic32(res);
            }
            _ => {}
        }
        4
    }

    // ── CMP ──────────────────────────────────────────────────────────────────
    unsafe fn exec_cmp(&mut self, opcode: u16) -> u32 {
        let reg = ((opcode >> 9) & 7) as usize;
        let size = ((opcode >> 6) & 3) as u8;
        let mode = ((opcode >> 3) & 7) as u8;
        let ea_reg = (opcode & 7) as u8;

        match size {
            0 => {
                let dn = (self.state.d[reg] & 0xFF) as u8;
                let (_, ea) = self.ea_read_byte(mode, ea_reg);
                let res = dn.wrapping_sub(ea);
                self.set_flags_logic16(res as u16);
            }
            1 => {
                let dn = (self.state.d[reg] & 0xFFFF) as u16;
                let (_, ea) = self.ea_read16(mode, ea_reg);
                let res = dn.wrapping_sub(ea);
                self.set_flags_logic16(res);
            }
            2 => {
                let dn = self.state.d[reg];
                let (_, ea) = self.ea_read32(mode, ea_reg);
                let res = dn.wrapping_sub(ea);
                self.set_flags_logic32(res);
            }
            _ => {}
        }
        4
    }

    // ── AND ──────────────────────────────────────────────────────────────────
    unsafe fn exec_and(&mut self, opcode: u16) -> u32 {
        let reg = ((opcode >> 9) & 7) as usize;
        let dir = (opcode >> 8) & 1;
        let size = ((opcode >> 6) & 3) as u8;
        let mode = ((opcode >> 3) & 7) as u8;
        let ea_reg = (opcode & 7) as u8;

        match size {
            0 => {
                let dn = (self.state.d[reg] & 0xFF) as u8;
                let (_, ea) = self.ea_read_byte(mode, ea_reg);
                let res = dn & ea;
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_FF00) | (res as u32);
                } else {
                    self.ea_write_byte(mode, ea_reg, res);
                }
                self.set_flags_logic16(res as u16);
            }
            1 => {
                let dn = (self.state.d[reg] & 0xFFFF) as u16;
                let (_, ea) = self.ea_read16(mode, ea_reg);
                let res = dn & ea;
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_0000) | (res as u32);
                } else {
                    self.ea_write16(mode, ea_reg, res);
                }
                self.set_flags_logic16(res);
            }
            2 => {
                let dn = self.state.d[reg];
                let (_, ea) = self.ea_read32(mode, ea_reg);
                let res = dn & ea;
                if dir == 0 {
                    self.state.d[reg] = res;
                } else {
                    self.ea_write32(mode, ea_reg, res);
                }
                self.set_flags_logic32(res);
            }
            _ => {}
        }
        4
    }

    // ── ADD ──────────────────────────────────────────────────────────────────
    unsafe fn exec_add(&mut self, opcode: u16) -> u32 {
        let reg = ((opcode >> 9) & 7) as usize;
        let dir = (opcode >> 8) & 1;
        let size = ((opcode >> 6) & 3) as u8;
        let mode = ((opcode >> 3) & 7) as u8;
        let ea_reg = (opcode & 7) as u8;

        match size {
            0 => {
                let dn = (self.state.d[reg] & 0xFF) as u8;
                let (_, ea) = self.ea_read_byte(mode, ea_reg);
                let res = if dir == 0 { dn.wrapping_add(ea) } else { ea.wrapping_add(dn) };
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_FF00) | (res as u32);
                } else {
                    self.ea_write_byte(mode, ea_reg, res);
                }
                self.set_flags_logic16(res as u16);
            }
            1 => {
                let dn = (self.state.d[reg] & 0xFFFF) as u16;
                let (_, ea) = self.ea_read16(mode, ea_reg);
                let res = if dir == 0 { dn.wrapping_add(ea) } else { ea.wrapping_add(dn) };
                if dir == 0 {
                    self.state.d[reg] = (self.state.d[reg] & 0xFFFF_0000) | (res as u32);
                } else {
                    self.ea_write16(mode, ea_reg, res);
                }
                self.set_flags_logic16(res);
            }
            2 => {
                let dn = self.state.d[reg];
                let (_, ea) = self.ea_read32(mode, ea_reg);
                let res = if dir == 0 { dn.wrapping_add(ea) } else { ea.wrapping_add(dn) };
                if dir == 0 {
                    self.state.d[reg] = res;
                } else {
                    self.ea_write32(mode, ea_reg, res);
                }
                self.set_flags_logic32(res);
            }
            _ => {}
        }
        4
    }

    // ── Shifts / Rotates ─────────────────────────────────────────────────────
    unsafe fn exec_shift(&mut self, opcode: u16) -> u32 {
        let dr = (opcode >> 8) & 1; // 0 = right, 1 = left
        let size = ((opcode >> 6) & 3) as u8;
        let ir = (opcode >> 5) & 1; // 0 = count/reg, 1 = data register count
        let count_reg = ((opcode >> 9) & 7) as usize;
        let reg = (opcode & 7) as usize;
        let count = if ir == 0 {
            if count_reg == 0 { 8 } else { count_reg as u32 }
        } else {
            self.state.d[count_reg] & 0x3F
        };

        let (val, mask) = match size {
            0 => (self.state.d[reg] & 0xFF, 0xFFu32),
            1 => (self.state.d[reg] & 0xFFFF, 0xFFFFu32),
            2 => (self.state.d[reg], 0xFFFF_FFFFu32),
            _ => (0, 0),
        };

        let _msb = match size {
            0 => 0x80u32,
            1 => 0x8000u32,
            2 => 0x8000_0000u32,
            _ => 0,
        };

        let result;
        if dr == 0 {
            // Logical right shift (LSR)
            result = val >> count;
        } else {
            // Logical left shift (LSL)
            result = (val << count) & mask;
        }

        self.state.d[reg] = (self.state.d[reg] & !mask) | result;
        self.set_flags_logic32(result);
        if count != 0 {
            // C/X set from last bit shifted out
            let last_bit = if dr == 0 {
                (val >> (count - 1)) & 1
            } else {
                (val >> (mask.count_ones() as u32 - count)) & 1
            };
            if last_bit != 0 {
                self.state.sr |= FLAG_C | FLAG_X;
            } else {
                self.state.sr &= !(FLAG_C | FLAG_X);
            }
        }
        if count == 0 {
            self.state.sr &= !FLAG_C;
        }
        8 + (count as u32 * 2)
    }

    // ── Illegal / Unimplemented ──────────────────────────────────────────────
    unsafe fn illegal(&mut self) -> u32 {
        self.state.halted = 1;
        4
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Unit Tests
// ═════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reset() {
        let mut cpu = M68K::new();
        cpu.reset(0x1000);
        assert_eq!(cpu.state.pc, 0x1000);
        assert_eq!(cpu.state.sr & FLAG_S, FLAG_S);
    }

    #[test]
    fn test_moveq() {
        let mut cpu = M68K::new();
        cpu.reset(0x1000);
        // MOVEQ #0x7F, D0 -> opcode 0x7E00 ??? Actually MOVEQ #<data>, Dn is 0x7000 | (reg<<9) | data
        // MOVEQ #0x7F, D0 => 0x707F
        cpu.state.d[0] = 0;
        let cycles = unsafe { cpu.execute_one_with_opcode(0x707F) };
        assert_eq!(cpu.state.d[0], 0x7F);
        assert_eq!(cycles, 4);
    }

    #[test]
    fn test_addq_d0() {
        let mut cpu = M68K::new();
        cpu.reset(0x1000);
        cpu.state.d[0] = 5;
        // ADDQ.L #3, D0 -> data=3, size=2(10), mode=0, reg=0 => 0x5080
        let cycles = unsafe { cpu.execute_one_with_opcode(0x5080) };
        assert_eq!(cpu.state.d[0], 8);
        assert_eq!(cycles, 4);
    }
}

// Test helper
impl M68K {
    unsafe fn execute_one_with_opcode(&mut self, opcode: u16) -> u32 {
        self.state.pc = self.state.pc.wrapping_sub(2);
        let _old_pc = self.state.pc;
        // We need to inject opcode into memory; use a test bus stub in real tests.
        // For these minimal tests, we will directly decode from provided opcode.
        match opcode >> 12 {
            0x0 => self.exec_group0(opcode),
            0x1 => self.exec_move_byte(opcode),
            0x2 => self.exec_move_long(opcode),
            0x3 => self.exec_move_word(opcode),
            0x4 => self.exec_group4(opcode),
            0x5 => self.exec_addq_subq(opcode),
            0x6 => self.exec_bcc(opcode),
            0x7 => self.exec_moveq(opcode),
            0x8 => self.exec_or(opcode),
            0x9 => self.exec_sub(opcode),
            0xB => self.exec_cmp(opcode),
            0xC => self.exec_and(opcode),
            0xD => self.exec_add(opcode),
            0xE => self.exec_shift(opcode),
            _ => self.illegal(),
        }
    }
}
