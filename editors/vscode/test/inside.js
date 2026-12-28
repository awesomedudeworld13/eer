// Runs inside VS Code.
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vscode = require('vscode');
const { rename } = require('../extension');

const sleep = ms => new Promise(done => setTimeout(done, ms));

/// Waits until it is true, and fails after a while.
async function until(what, test) {
    for (let i = 0; i < 200; i++) {
        const result = await test();
        if (result) return result;
        await sleep(100);
    }
    const all = vscode.languages.getDiagnostics().map(([u, d]) => `${u.fsPath}: ${d.map(x => x.message).join(' / ')}`);
    assert.fail(`${what} did not happen. Shown are:\n${all.join('\n')}`);
}

const mistakes = document => vscode.languages.getDiagnostics(document.uri);

async function edit(document, change) {
    const e = new vscode.WorkspaceEdit();
    change(e);
    assert(await vscode.workspace.applyEdit(e));
}

const steps = {
    async 'a mistake is shown at the right place'(at) {
        const d = await vscode.workspace.openTextDocument(at('wrong.eer'));
        await vscode.window.showTextDocument(d);
        assert.strictEqual(d.languageId, 'eer');
        const [m] = await until('the mistake', () => mistakes(d).length === 1 && mistakes(d));
        assert.match(m.message, /^there is no variable called `cuont`/);
        assert.strictEqual(d.getText(m.range), 'cuont');
    },
    async 'one click fixes it, without saving'(at) {
        const d = await vscode.workspace.openTextDocument(at('wrong.eer'));
        const [m] = mistakes(d);
        const actions = await vscode.commands.executeCommand('vscode.executeCodeActionProvider', d.uri, m.range);
        const fix = actions.find(a => a.title === 'Change to `count`');
        assert(fix, actions.map(a => a.title).join());
        assert(await vscode.workspace.applyEdit(fix.edit));
        await until('the end of the mistake', () => mistakes(d).length === 0);
        assert(d.isDirty);
        assert.match(d.getText(), /print\(count\)/);
        await d.save();
    },
    async 'files know each other'(at) {
        const main = await vscode.workspace.openTextDocument(at('main.eer'));
        const dog = await vscode.workspace.openTextDocument(at('Dog.eer'));
        await sleep(1500);
        assert.deepStrictEqual([mistakes(main), mistakes(dog)], [[], []], 'a file without `main` is fine');
        await edit(dog, e => e.replace(dog.uri, new vscode.Range(3, 11, 3, 16), 'talk'));
        await dog.save();
        const [m] = await until('the mistake in the other file', () => mistakes(main).length > 0 && mistakes(main));
        assert.match(m.message, /`Dog` has no method `speak`/);
        await edit(dog, e => e.replace(dog.uri, new vscode.Range(3, 11, 3, 15), 'speak'));
        await dog.save();
        await until('the end of the mistake', () => mistakes(main).length === 0);
    },
    async 'a program that is in no file yet'() {
        const d = await vscode.workspace.openTextDocument({ language: 'eer', content: 'void main() { int x = "a"; }' });
        const [m] = await until('the mistake', () => mistakes(d).length === 1 && mistakes(d));
        assert.match(m.message, /cannot use `String` as `int`/);
        await edit(d, e => e.delete(d.uri, new vscode.Range(0, 0, 0, 100)));
        await until('the end of the mistake', () => mistakes(d).length === 0);
    },
    async 'fast typing'(at) {
        const d = await vscode.workspace.openTextDocument(at('wrong.eer'));
        for (let i = 0; i < 40; i++) {
            await edit(d, e => e.insert(d.uri, new vscode.Position(2, 0), ' oops'));
            await sleep(i % 10 * 40);
        }
        await until('a mistake', () => mistakes(d).length > 0);
        await edit(d, e => e.replace(d.uri, new vscode.Range(2, 0, 3, 0), '}\n'));
        await until('the end of all mistakes', () => mistakes(d).length === 0);
        await sleep(600);
        assert.strictEqual(mistakes(d).length, 0, 'an old check has the last word');
        await d.save();
    },
    async 'suggestions'() {
        const type = async text => {
            const d = await vscode.workspace.openTextDocument({ language: 'eer', content: text.replace('|', '') });
            return [d.uri, d.positionAt(text.indexOf('|')), d];
        };
        const suggest = async text => {
            const [uri, at] = await type(text);
            const list = await vscode.commands.executeCommand('vscode.executeCompletionItemProvider', uri, at, '.');
            return new Map(list.items.map(i => [i.label.label || i.label, i]));
        };
        const names = await suggest('record P(int age) {}\nvoid main() {\n    var all = List.of(new P(1));\n    all.map(p -> p.|)\n}\n');
        assert.strictEqual(names.get('age').insertText.value, 'age()');
        assert.strictEqual(names.get('age').label.description, 'int');
        assert(!names.has('print'), 'only members after a dot');
        const args = await suggest('void main() { var m = new XGBoost(|); }');
        assert.strictEqual(args.get('rounds').insertText, 'rounds = ');
        assert.match(args.get('rounds').label.detail, /^ = \d+$/);
        assert.strictEqual((await suggest('void main() { int coun| }')).size, 0, 'a new name');
    },
    async 'explanations and declarations'(at) {
        const main = at('main.eer');
        const place = new vscode.Position(2, 16); // speak
        await vscode.workspace.openTextDocument(main);
        const [hover] = await vscode.commands.executeCommand('vscode.executeHoverProvider', main, place);
        assert.match(hover.contents[0].value, /String speak\(\)/);
        const [declared] = await vscode.commands.executeCommand('vscode.executeDefinitionProvider', main, place);
        assert.match(declared.uri.fsPath, /Dog\.eer$/);
        assert.strictEqual(declared.range.start.line, 3);
        const d = await vscode.workspace.openTextDocument({ language: 'eer', content: 'void main() { print("a".substring(1, )); }' });
        const help = await vscode.commands.executeCommand('vscode.executeSignatureHelpProvider', d.uri, new vscode.Position(0, 37), ',');
        assert.match(help.signatures[help.activeSignature].label, /substring\(int from, int to\)/);
        assert.strictEqual(help.activeParameter, 1);
    },
    async 'finding all uses'(at) {
        const main = at('main.eer'), dog = at('Dog.eer');
        const uses = async (uri, line, character) => {
            const found = await vscode.commands.executeCommand('vscode.executeReferenceProvider', uri, new vscode.Position(line, character));
            return found.map(l => `${path.basename(l.uri.fsPath)}:${l.range.start.line}`).sort();
        };
        assert.deepStrictEqual(await uses(main, 2, 16), ['Dog.eer:3', 'main.eer:2', 'main.eer:3']);
        // Only the other file knows `main.eer`, but it is in the same folder.
        assert.deepStrictEqual(await uses(dog, 3, 12), ['Dog.eer:3', 'main.eer:2', 'main.eer:3']);
    },
    async 'changing names'(at) {
        const { token } = new vscode.CancellationTokenSource();
        const main = await vscode.workspace.openTextDocument(at('main.eer'));
        const before = [main.getText(), fs.readFileSync(at('Dog.eer').fsPath, 'utf8')];
        const change = async (uri, line, character, name) => {
            // The command for this makes a mess of changes that also give files new names.
            const e = await rename(await vscode.workspace.openTextDocument(uri), new vscode.Position(line, character), name, token);
            assert(await vscode.workspace.applyEdit(e));
            for (const d of vscode.workspace.textDocuments) if (d.isDirty && !d.isUntitled) await d.save();
        };
        await change(main.uri, 2, 16, 'say');
        await until('the new name', () => /\bsay\(/.test(fs.readFileSync(at('Dog.eer').fsPath, 'utf8')) && /\.say\(/.test(main.getText()));
        await change(main.uri, 2, 16, 'speak');
        // The file of a class gets the new name too.
        const place = before[0].split('\n').findIndex(l => l.includes('new Dog'));
        const column = before[0].split('\n')[place].indexOf('Dog');
        await change(main.uri, place, column, 'Hound');
        await until('the new file', () => fs.existsSync(at('Hound.eer').fsPath) && !fs.existsSync(at('Dog.eer').fsPath));
        assert.match(main.getText(), /new Hound/);
        await change(main.uri, place, column, 'Dog');
        await until('the old file', () => fs.existsSync(at('Dog.eer').fsPath));
        assert.deepStrictEqual([main.getText(), fs.readFileSync(at('Dog.eer').fsPath, 'utf8')], before);
        await until('no mistakes', () => mistakes(main).length === 0);
        await assert.rejects(change(main.uri, 2, 16, 'class'), /cannot be a name/);
        const d = await vscode.workspace.openTextDocument({ language: 'eer', content: 'void main() { int a = 1, b = 2; print(a + b); }' });
        await assert.rejects(change(d.uri, 0, 18, 'b'), /already/);
        await assert.rejects(vscode.commands.executeCommand('vscode.prepareRename', d.uri, new vscode.Position(0, 34)), /standard library|Only a name/);
    },
    async 'the Run button'(at) {
        const d = await vscode.workspace.openTextDocument(at('main.eer'));
        await vscode.window.showTextDocument(d);
        const ended = new Promise(done => vscode.tasks.onDidEndTaskProcess(e => done(e.exitCode)));
        await vscode.commands.executeCommand('eer.run');
        assert.strictEqual(await ended, 0);
        assert.strictEqual(fs.readFileSync(at('ran.txt').fsPath, 'utf8'), 'Rex!');
    },
    async 'debugging'(at) {
        if (process.platform === 'win32') return; // not there yet
        const d = await vscode.workspace.openTextDocument(at('main.eer'));
        await vscode.window.showTextDocument(d);
        // In a class of another file.
        vscode.debug.addBreakpoints([new vscode.SourceBreakpoint(new vscode.Location(at('Dog.eer'), new vscode.Position(3, 0)))]);
        const stopped = new Promise(done => vscode.debug.registerDebugAdapterTrackerFactory('eer', {
            createDebugAdapterTracker: session => ({
                onDidSendMessage: m => { if (m.event === 'stopped') done([session, m.body.threadId]); },
            }),
        }));
        const ended = new Promise(done => vscode.debug.onDidTerminateDebugSession(done));
        await vscode.commands.executeCommand('eer.debug');
        const [session, threadId] = await stopped;
        const { stackFrames } = await session.customRequest('stackTrace', { threadId });
        assert.deepStrictEqual(stackFrames.map(f => `${f.name}:${f.line}`), ['Dog.speak:4', 'main:3']);
        assert.strictEqual((await session.customRequest('evaluate', { expression: 'name', frameId: stackFrames[0].id })).result, '"Rex"');
        vscode.debug.removeBreakpoints(vscode.debug.breakpoints);
        await session.customRequest('continue', { threadId });
        await ended;
    },
    async 'building'(at) {
        await vscode.window.showTextDocument(await vscode.workspace.openTextDocument(at('main.eer')));
        const ended = new Promise(done => vscode.tasks.onDidEndTaskProcess(e => done(e.exitCode)));
        await vscode.commands.executeCommand('eer.build');
        assert.strictEqual(await ended, 0);
        assert(fs.existsSync(at(process.platform === 'win32' ? 'main.exe' : 'main').fsPath));
    },
};

exports.run = async () => {
    const folder = vscode.workspace.workspaceFolders[0].uri.fsPath;
    for (const [name, step] of Object.entries(steps)) {
        try {
            await step(file => vscode.Uri.file(path.join(folder, file)));
        } catch (e) {
            throw new Error(`${name}: ${e.stack}`);
        }
        console.log(`ok: ${name}`);
    }
};
