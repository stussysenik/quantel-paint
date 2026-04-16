# Quantel Paintbox Emulator

This project is a multi-language emulator for the classic Quantel Paintbox graphics workstation. It aims to faithfully recreate the hardware and software environment of the original machine, allowing for the preservation and study of this iconic piece of digital art history.

## Architecture

The emulator is built with a modern technology stack, leveraging the strengths of several languages:

*   **Frontend (macOS):** The main user interface is a native macOS application written in **Swift** using the **SwiftUI** framework. It communicates with the emulation core and renders the emulated video output using **Metal**.

*   **Emulation Core (C++):** The core logic of the 68000 CPU and other custom hardware is being implemented in **C++20**. This layer uses C++ interoperability to communicate seamlessly with the Swift frontend.

*   **Low-Level Components (Rust & Zig):** Supporting libraries for memory management, hardware simulation, and other performance-critical tasks are written in **Rust** and **Zig**. These are compiled into static libraries (`libquantelrust.a`, `libquantelzig.a`) and linked into the main application.

## Getting Started

This project uses [Nix](https://nixos.org/) to provide a consistent and reproducible development environment.

### Prerequisites

1.  Install [Nix](https://nixos.org/download.html).
2.  Enable [Nix Flakes](https://nixos.wiki/wiki/Flakes).

### Building

1.  **Enter the Development Shell:**
    Open your terminal in the project root and run:
    ```bash
    nix develop
    ```
    This will download all the necessary compilers (Swift, Rust, Zig, C++) and SDKs, placing you in a shell where the project can be built.

2.  **Build the Swift Package:**
    Once inside the Nix shell, you can build the main macOS application:
    ```bash
    swift build
    ```

**Note:** The build process for the Rust and Zig libraries is currently manual and their pre-compiled artifacts are stored in `lib/macos`. The Swift package links against these pre-compiled libraries. The `Package.swift` file contains hardcoded paths to these libraries, which will need to be generalized for wider collaboration.

## Vision

The long-term vision for this project is to create a fully functional and user-friendly Quantel Paintbox emulator. This includes:

*   Accurate emulation of the 68000 CPU and custom Quantel hardware.
*   A pixel-perfect rendering pipeline for the distinctive Paintbox look.
*   Full support for the original tablet and input controls.
*   The ability to load, use, and save original Paintbox projects.

By open-sourcing this effort, we hope to build a community of developers and enthusiasts who can help preserve this important part of computing and art history.
