# Crypto Compression Console

## Overview
The **Crypto Compression Console** is an educational tool designed to demonstrate the principles of cryptography and data compression. It consists of two main components:

1. **Rust-based CLI Tool:** Allows users to encode, decode, and compress data directly from the command-line interface (CLI).
2. **Web-based Terminal Showcase:** A JavaScript-powered web interface that emulates the CLI tool's functionality, enabling users to interact with the application in a browser.

This project combines cryptographic concepts, compression algorithms, and interactive user interfaces to provide an engaging learning experience. The focus is on making these concepts accessible, with clear visual feedback and high-contrast design aesthetics.

## Features
- **Base64 Encoding and Decoding:** Transform input data into Base64 format or revert it back to its original format.
- **Run-Length Encoding (RLE) Compression:** Apply a simple compression algorithm to encoded data, with adjustable compression levels.
- **Interactive CLI Interface:** Receive clear visual feedback using color-coded text and warnings for educational purposes.
- **Web Showcase:** A high-contrast, high-typography web-based showcase to simulate the CLI tool and make the functionality accessible without setting up a Rust environment.

## Visual Identity
The project follows a design principle focused on:
- **High-contrast colors:** For clear visibility and accessibility.
- **Oversized typography:** Making key information prominent and ensuring readability.
- **Intentional asymmetry:** Providing a modern, dynamic look.

## CLI Tool

The CLI tool is implemented in Rust, using the `termion` library for terminal-based interactions. 

### How to Run the CLI Tool

1. Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed on your system.
2. Clone the repository:
   ```bash
   git clone https://github.com/your-username/crypto-compression-console.git
   cd crypto-compression-console
   ```
3. Build the project:
   ```bash
   cargo build --release
   ```
4. Run the tool with the following syntax:
   ```bash
   ./target/release/crypto-compression-console <operation> <input> [compression_level]
   ```

### Example Usage:
- **Encode a string:**
  ```bash
  ./target/release/crypto-compression-console encode "Hello, World!"
  ```
- **Decode a Base64 string:**
  ```bash
  ./target/release/crypto-compression-console decode "SGVsbG8sIFdvcmxkIQ=="
  ```
- **Encode and compress a string with level 5 compression:**
  ```bash
  ./target/release/crypto-compression-console encode "Hello, Hello!" 5
  ```

### Example Output:
When you run the command:
```bash
./target/release/crypto-compression-console encode "Hello, World!"
```
You might see an output like:
```
ENCODE Result:
SGVsbG8sIFdvcmxkIQ==
```

If you add compression with a level:
```bash
./target/release/crypto-compression-console encode "Hellooooo" 4
```
You might see an output like:
```
ENCODE Result:
SGVsb282 [Compressed: 4]
```

## Web-Based Terminal Showcase

To make the tool accessible to users without a Rust development environment, a web-based implementation is included. This consists of `index.html` and `js/script.js`, which emulate the CLI functionality in a terminal-style web application.

### How to Use the Web Showcase
1. Open `index.html` in any modern web browser.
2. Interact with the terminal-like interface to encode, decode, and compress data. The interface includes:
   - **Encode Button:** Triggers the encoding process.
   - **Decode Button:** Triggers the decoding process.
   - **Compression Slider:** Adjusts the compression level and dynamically updates the compression ratio display.
3. View the results directly in the browser, with high-contrast visualization and clear typography.

### Demo
To see the web showcase in action, visit the [GitHub Pages live demo](https://your-username.github.io/crypto-compression-console/).

## What It Demonstrates
1. **Encoding and Decoding:** Learn how Base64 encoding works and how the original data can be retrieved.
2. **Compression Concepts:** Understand the principles and trade-offs of data compression using Run-Length Encoding (RLE).
3. **Visual Feedback:** Observe the effects of different operations with intuitive visual indicators and clear, high-contrast results.

## Technical Stack
The project is built using:
- **Rust:** For the backend CLI tool, ensuring high performance and reliability.
- **Termion:** A library for advanced terminal manipulations in Rust.
- **JavaScript:** To emulate the CLI tool as a web-based application.
- **HTML/CSS:** For styling the web terminal interface with high-contrast, oversized typography, and modern design.

## Development Notes
If you're contributing to the project:
- Ensure Rust code adheres to idiomatic practices using `cargo fmt` and `cargo clippy`.
- Maintain consistency between the Rust CLI tool and the JavaScript web showcase. For any updates to the CLI logic, replicate the changes in `js/script.js`.
- Test the web showcase across major browsers for compatibility.

## License
This project is licensed under the MIT License. See `LICENSE` for details.

---

Feel free to reach out if you have questions or feedback about the project. Happy encoding and compressing!