// JavaScript emulation of CLI commands

// State to track terminal content and user input
const state = {
    terminalContent: "",
    inputCommand: "encode", // Default command
    inputText: "", // User input text
    compressionLevel: 5, // Default compression level
};

/**
 * Sends a command and triggers output generation.
 * @param {string} command - The user command (e.g., 'encode', 'decode').
 * @param {string} input - The input data for encoding or decoding.
 */
function send_command(command, input) {
    if (!command || !input) {
        update_terminal("Error: Command and input are required.");
        return;
    }

    // Simulating encoding/decoding operation
    let output;
    try {
        if (command === "encode") {
            const encoded = btoa(input); // Base64 encoding
            output = state.compressionLevel ? compress_data(encoded, state.compressionLevel) : encoded;
            update_terminal(`Encoding input: "${input}" -> Base64: ${encoded}`);
        } else if (command === "decode") {
            const decoded = atob(input); // Base64 decoding
            output = decoded;
            update_terminal(`Decoding input: "${input}" -> Decoded: ${decoded}`);
        } else {
            throw new Error(`Unknown command: ${command}`);
        }

        update_terminal(`${command.toUpperCase()} Result:
${output}
`);
    } catch (err) {
        update_terminal(`Error: ${err.message}`);
    }
}

/**
 * Simulates data compression using a basic Run-Length Encoding (RLE) algorithm.
 * @param {string} data - The string to compress.
 * @param {number} level - Compression level (1-9).
 * @returns {string} - The compressed string.
 */
function compress_data(data, level) {
    let compressed = "";
    let count = 1;

    for (let i = 0; i < data.length; i++) {
        if (data[i] === data[i + 1]) {
            count++;
        } else {
            compressed += data[i];
            if (count > 1) {
                compressed += count;
                if (count > level) {
                    update_terminal(`Warning: Compression level exceeded for character '${data[i]}'.\n`);
                }
            }
            count = 1;
        }
    }

    return compressed;
}

/**
 * Updates the terminal content with the provided text.
 * @param {string} text - The text to append to the terminal.
 */
function update_terminal(text) {
    state.terminalContent += text + "\n";
    render_terminal();
}

/**
 * Renders the terminal content to the DOM.
 */
function render_terminal() {
    const display = document.getElementById("display");
    display.textContent = state.terminalContent;
}

// Setting up event listeners for UI controls
const inputField = document.getElementById("input-data");
const operationSelect = document.getElementById("operation");

inputField.addEventListener("input", (e) => {
    state.inputText = e.target.value;
    update_terminal(`Input updated: ${state.inputText}`);
});

operationSelect.addEventListener("change", (e) => {
    state.inputCommand = e.target.value;
    update_terminal(`Operation changed to: ${state.inputCommand}`);
});

document.getElementById("execute").addEventListener("click", () => {
    send_command(state.inputCommand, state.inputText);
});

document.getElementById("compression-level").addEventListener("input", (e) => {
    state.compressionLevel = +e.target.value;
    document.getElementById("compression-level-value").textContent = state.compressionLevel;
    update_terminal(`Compression level set to: ${state.compressionLevel}`);
});

// Initial terminal message
update_terminal("Welcome to the Crypto Compression Console!\nType a message, choose an operation, and get started.\n");