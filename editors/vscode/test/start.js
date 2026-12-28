// Starts a real VS Code with the extension, and runs inside.js in it.
//
// EER is the compiler (default: target/release/eer), VSCODE an unpacked VS Code to use instead of a download.
const fs = require('fs');
const os = require('os');
const path = require('path');
const { runTests } = require('@vscode/test-electron');

async function main() {
    const root = path.join(__dirname, '../../..');
    const folder = fs.mkdtempSync(path.join(os.tmpdir(), process.platform === 'win32' ? 'eer-code-' : 'eer code ')); // with spaces, but not on Windows, where runTests cannot pass them on
    const files = {
        'main.eer': 'void main() {\n    var dog = new Dog("Rex");\n    print(dog.speak());\n    writeFile("ran.txt", dog.speak());\n}\n',
        'Dog.eer': 'class Dog {\n    String name;\n    Dog(String name) { this.name = name; }\n    String speak() { return name + "!"; }\n}\n',
        'wrong.eer': 'void main() {\n    String s = "é😀"; int count = 1; print(cuont);\n}\n',
        '.vscode/settings.json': '{}',
    };
    for (const [name, text] of Object.entries(files)) {
        fs.mkdirSync(path.dirname(path.join(folder, name)), { recursive: true });
        fs.writeFileSync(path.join(folder, name), text);
    }
    const user = fs.mkdtempSync(path.join(os.tmpdir(), 'eer-user-'));
    fs.mkdirSync(path.join(user, 'User'));
    fs.writeFileSync(path.join(user, 'User/settings.json'),
        JSON.stringify({ 'eer.path': process.env.EER || path.join(root, process.platform === 'win32' ? 'target/release/eer.exe' : 'target/release/eer'), 'telemetry.telemetryLevel': 'off' }));
    try {
        await runTests({
            vscodeExecutablePath: process.env.VSCODE,
            extensionDevelopmentPath: path.join(__dirname, '..'),
            extensionTestsPath: path.join(__dirname, 'inside.js'),
            launchArgs: [folder, `--user-data-dir=${user}`, '--disable-extensions', '--disable-workspace-trust', '--no-sandbox', '--disable-gpu', '--skip-welcome'],
        });
    } finally {
        fs.rmSync(folder, { recursive: true, force: true });
        fs.rmSync(user, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
    }
}

main().catch(e => { console.error(String(e)); process.exit(1); });
