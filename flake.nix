{
  description = "A development environment for the Q-Legacy Quantel Paintbox Emulator";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          config.apple_sdk.frameworks = with pkgs.apple_sdk_11_0.frameworks; [
            CoreFoundation
            Foundation
            AppKit
            Metal
            MetalKit
            Security
          ];
        };
      in
      {
        devShell = pkgs.mkShell {
          buildInputs = [
            pkgs.zig
            pkgs.rustc
            pkgs.cargo
            pkgs.swift
            
            # macOS specific build tools
            pkgs.libiconv
            pkgs.apple_sdk_11_0.xcodebuild
          ];

          # Environment variables needed for the build
          shellHook = ''
            export SDKROOT=${pkgs.apple_sdk_11_0.AppleSDK.sdk}
          '';
        };
      }
    );
}
