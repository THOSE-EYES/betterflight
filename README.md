# ✈️ BetterFlight

**BetterFlight** is modern, high-performance flight controller firmware designed for both multi-rotor and fixed-wing aircraft. 

Built as a reimagined version of [Betaflight](https://github.com/betaflight/betaflight), this project is implemented entirely in **Rust** — unlocking the power of safety, speed, and reliability for embedded flight systems.

## 🚀 Features

- Rust-based core for enhanced memory safety and performance
- Modular architecture for flexible target support
- Designed for STM32 microcontrollers
- Focused on clean code, modern tooling, and future extensibility

## 🛠️ Building BetterFlight

To build BetterFlight for STM32 targets, follow these steps:

### ⚙️ Prerequisites

Make sure you have the following tools installed:

- [Rust](https://www.rust-lang.org/tools/install) (preferably via [rustup](https://rustup.rs/))
- ARM target support:
  ```sh
  rustup target add thumbv7em-none-eabihf
  ````

* [cargo-binutils](https://github.com/rust-embedded/cargo-binutils) and LLVM tools:

  ```sh
  cargo install cargo-binutils
  rustup component add llvm-tools-preview
  ```
* [probe-rs](https://probe.rs/) for flashing/debugging STM32:

  ```sh
  cargo install probe-rs
  ```

### 🔨 Build Instructions

1. Clone the repository:

   ```sh
   git clone https://github.com/your-org/betterflight.git
   cd betterflight
   ```

2. Build the firmware for an STM32 target (e.g., STM32F4 series):

   ```sh
   cargo build --release --target thumbv7em-none-eabihf
   ```

3. (Optional) Flash to device using `probe-rs`:

   ```sh
   cargo flash --chip <CHIP_NAME> --release
   ```

   Replace `<CHIP_NAME>` with your exact MCU model (e.g., `STM32F405RG`).

## 🤝 Contributing

We welcome contributions! To get started, please read our [CONTRIBUTING.md](CONTRIBUTING.md) guide.

Whether you're improving documentation, fixing bugs, or implementing new features — we appreciate your help.

## 📄 License

BetterFlight is distributed under the terms of the **GNU General Public License v3.0**. See the [LICENSE](LICENSE) file for full details.