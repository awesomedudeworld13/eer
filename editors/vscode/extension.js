// Finds mistakes with `eer check`, and runs programs. There is nothing to compile here: VS Code
// loads this file as it is.

const vscode = require('vscode');
const { execFile } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

const PAUSE = 250; // milliseconds without typing before a check

let shown; // the mistakes that VS Code shows
let log;
let ownFolder; // for programs that are in no folder yet
let hasComplained = false;

/// By the address of each open document: the running check, and what the last one found.
const open = new Map();

function activate(context) {
    shown = vscode.languages.createDiagnosticCollection('eer');
    log = vscode.window.createOutputChannel('Eer');
    ownFolder = path.join(context.extensionPath, 'snippets');
    context.subscriptions.push(
        shown,
        log,
        vscode.workspace.onDidOpenTextDocument(check),
        vscode.workspace.onDidCloseTextDocument(forget),
        vscode.workspace.onDidChangeTextDocument(e => {
            if (e.contentChanges.length > 0 && setting('checkWhileTyping')) check(e.document, PAUSE);
        }),
        // Other files may depend on it.
        vscode.workspace.onDidSaveTextDocument(d => { if (/\.(eer|java)$/.test(d.fileName)) checkAll(); }),
        vscode.workspace.onDidGrantWorkspaceTrust(checkAll),
        vscode.workspace.onDidChangeConfiguration(e => {
            if (!e.affectsConfiguration('eer')) return;
            hasComplained = false;
            checkAll();
        }),
        vscode.commands.registerCommand('eer.run', () => start('run')),
        vscode.commands.registerCommand('eer.build', () => start('build')),
        vscode.languages.registerCodeActionsProvider('eer', { provideCodeActions: fixes }, {
            providedCodeActionKinds: [vscode.CodeActionKind.QuickFix],
        }),
    );
    checkAll();
}

function deactivate() {
    for (const o of open.values()) stop(o);
}

function setting(name) {
    return vscode.workspace.getConfiguration('eer').get(name);
}

/// VS Code may have been started before the installer changed the PATH.
function program() {
    const wanted = setting('path') || 'eer';
    const usual = path.join(os.homedir(), '.local', 'bin', 'eer');
    if (wanted !== 'eer' || !fs.existsSync(usual)) return wanted;
    const isOnPath = (process.env.PATH || '').split(path.delimiter).some(p => p && fs.existsSync(path.join(p, 'eer')));
    return isOnPath ? wanted : usual;
}

// ----- mistakes -----

function checkAll() {
    for (const d of vscode.workspace.textDocuments) check(d);
}

function check(document, pause = 0) {
    const isFile = document.uri.scheme === 'file';
    if (document.languageId !== 'eer' || !(isFile || document.isUntitled) || !vscode.workspace.isTrusted) return;
    const key = document.uri.toString();
    if (!open.has(key)) open.set(key, { document, found: new Map() });
    const o = open.get(key);
    stop(o);
    o.timer = setTimeout(() => runCheck(o), pause);
}

function stop(o) {
    clearTimeout(o.timer);
    if (o.process) o.process.kill();
    o.process = undefined;
}

function forget(document) {
    const o = open.get(document.uri.toString());
    if (!o) return;
    stop(o);
    open.delete(document.uri.toString());
    show();
}

function runCheck(o) {
    const { document } = o;
    const folder = document.isUntitled ? ownFolder : path.dirname(document.uri.fsPath);
    const name = document.isUntitled ? 'untitled.eer' : path.basename(document.uri.fsPath);
    // `./`, so that a name such as `-x.eer` is no option.
    const args = ['check', '--json', '--stdin', './' + name];
    const child = execFile(program(), args, { cwd: folder, timeout: 20000, maxBuffer: 1 << 26 }, (error, out, err) => {
        if (o.process !== child) return; // there is a newer one
        o.process = undefined;
        let mistakes;
        try {
            mistakes = JSON.parse(out);
        } catch (e) {
            complain(error, err);
            return;
        }
        o.found = new Map();
        const main = path.join(folder, name);
        for (const m of mistakes) {
            const { uri, diagnostic } = convert(m, folder, main, document.uri);
            const key = uri.toString();
            if (!o.found.has(key)) o.found.set(key, []);
            o.found.get(key).push(diagnostic);
        }
        show();
    });
    o.process = child;
    child.stdin.on('error', () => {}); // it may end before it has read everything
    child.stdin.end(document.getText());
}

function convert(m, folder, main, mainUri) {
    const uriOf = place => {
        const file = path.resolve(folder, place.file);
        return file === main ? mainUri : vscode.Uri.file(file);
    };
    // A mistake inside the library is about the code that uses it.
    let place = m;
    if (m.isLibrary) place = m.notes.find(n => !n.isLibrary) || { file: main, start: { line: 0, character: 0 }, end: { line: 0, character: 0 } };
    const diagnostic = new vscode.Diagnostic(rangeOf(place), [m.message, m.label && !m.label.startsWith('expected `') && `(${m.label})`].filter(Boolean).join(' ')
        + m.help.map(h => '\n' + h).join(''), vscode.DiagnosticSeverity.Error);
    diagnostic.source = 'eer';
    diagnostic.relatedInformation = m.notes.filter(n => !n.isLibrary)
        .map(n => new vscode.DiagnosticRelatedInformation(new vscode.Location(uriOf(n), rangeOf(n)), n.message));
    return { uri: uriOf(place), diagnostic };
}

function rangeOf(place) {
    const { start, end } = place;
    // Something has to be there to underline.
    const isEmpty = start.line === end.line && start.character === end.character;
    return new vscode.Range(start.line, start.character, end.line, end.character + (isEmpty ? 1 : 0));
}

/// Puts together what the checks of all open files have found.
function show() {
    const all = new Map();
    for (const [checked, o] of open) {
        for (const [file, list] of o.found) {
            // The others only know the file as it was saved.
            if (file !== checked && open.has(file) && open.get(file).document.isDirty) continue;
            if (!all.has(file)) all.set(file, new Map());
            for (const d of list) all.get(file).set(`${d.range.start.line}:${d.range.start.character}:${d.message}`, d);
        }
    }
    const old = [];
    shown.forEach(uri => old.push(uri));
    for (const uri of old) if (!all.has(uri.toString())) shown.delete(uri);
    for (const [file, list] of all) shown.set(vscode.Uri.parse(file), [...list.values()]);
}

/// `eer` itself did not work.
async function complain(error, text) {
    if (error && error.killed) return;
    log.appendLine(text || String(error));
    if (hasComplained) return;
    hasComplained = true;
    const isMissing = error && error.code === 'ENOENT';
    const isOld = /there is no option/.test(text);
    if (!isMissing && !isOld) return;
    const message = isMissing
        ? 'The program `eer` was not found, so mistakes cannot be shown.'
        : 'This `eer` is too old to show mistakes here.';
    const choice = await vscode.window.showWarningMessage(message, isMissing ? 'How to Install' : 'How to Update', 'Settings');
    if (choice === 'Settings') vscode.commands.executeCommand('workbench.action.openSettings', 'eer.path');
    else if (choice) vscode.env.openExternal(vscode.Uri.parse('https://github.com/awesomedudeworld13/eer#install'));
}

/// "did you mean `x`?" becomes a fix with one click.
function fixes(document, range, context) {
    const found = [];
    for (const d of context.diagnostics) {
        const better = d.source === 'eer' && /^did you mean `([\p{L}_$][\p{L}\p{N}_$]*)`\?/mu.exec(d.message);
        const wrong = /`([\p{L}_$][\p{L}\p{N}_$]*)`/u.exec(d.message);
        if (!better || !wrong) continue;
        // The mistake can be marked at more than the name.
        const text = document.getText(d.range);
        const word = new RegExp(`(?<![\\p{L}\\p{N}_$])${wrong[1].replace(/\$/g, '\\$')}(?![\\p{L}\\p{N}_$])`, 'gu');
        const places = [...text.matchAll(word)];
        if (places.length !== 1) continue;
        const from = document.offsetAt(d.range.start) + places[0].index;
        const fix = new vscode.CodeAction(`Change to \`${better[1]}\``, vscode.CodeActionKind.QuickFix);
        fix.diagnostics = [d];
        fix.isPreferred = true;
        fix.edit = new vscode.WorkspaceEdit();
        fix.edit.replace(document.uri, new vscode.Range(document.positionAt(from), document.positionAt(from + wrong[1].length)), better[1]);
        found.push(fix);
    }
    return found;
}

// ----- running -----

async function start(action) {
    const editor = vscode.window.activeTextEditor;
    if (!editor || editor.document.languageId !== 'eer') return;
    let { document } = editor;
    if (document.isUntitled) {
        const uri = await vscode.workspace.save(document.uri); // asks for a name
        if (!uri) return;
        document = await vscode.workspace.openTextDocument(uri);
    }
    // The program can have other files, which may not be saved either.
    for (const d of vscode.workspace.textDocuments) {
        if (d.isDirty && !d.isUntitled && /\.(eer|java)$/.test(d.fileName) && !await d.save()) return;
    }
    const file = document.uri.fsPath;
    const folder = path.dirname(file), name = path.basename(file);
    // No shell, so that spaces and quotes in names do no harm.
    const task = new vscode.Task(
        { type: 'process' }, vscode.TaskScope.Workspace, `${action} ${name}`, 'Eer',
        new vscode.ProcessExecution(program(), [action, './' + name], { cwd: folder }), []);
    task.presentationOptions = { focus: action === 'run', clear: true, showReuseMessage: false, panel: vscode.TaskPanelKind.Shared };
    try {
        return await vscode.tasks.executeTask(task);
    } catch (e) {
        vscode.window.showErrorMessage(`Cannot ${action} ${name}: ${e.message}`);
    }
}

module.exports = { activate, deactivate };
