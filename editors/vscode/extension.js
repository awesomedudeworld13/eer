// Finds mistakes with `eer check`, asks it what could be written, and runs programs. There is nothing to compile here: VS Code
// loads this file as it is.

const vscode = require('vscode');
const { execFile } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { Adapter } = require('./debugger');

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
        vscode.commands.registerCommand('eer.debug', debug),
        vscode.debug.registerDebugConfigurationProvider('eer', {
            provideDebugConfigurations: () => [{ type: 'eer', request: 'launch', name: 'Debug this program', program: '${file}' }],
            resolveDebugConfiguration: configure,
            resolveDebugConfigurationWithSubstitutedVariables: checkConfiguration,
        }),
        vscode.debug.registerDebugAdapterDescriptorFactory('eer', { createDebugAdapterDescriptor: connect }),
        vscode.languages.registerCodeActionsProvider('eer', { provideCodeActions: fixes }, {
            providedCodeActionKinds: [vscode.CodeActionKind.QuickFix],
        }),
        vscode.languages.registerCompletionItemProvider('eer', { provideCompletionItems: suggest }, '.', ':'),
        vscode.languages.registerHoverProvider('eer', { provideHover: explain }),
        vscode.languages.registerDefinitionProvider('eer', { provideDefinition: findDeclaration }),
        vscode.languages.registerReferenceProvider('eer', { provideReferences: findUses }),
        vscode.languages.registerRenameProvider('eer', { prepareRename, provideRenameEdits: rename }),
        vscode.languages.registerSignatureHelpProvider('eer', { provideSignatureHelp: showCall }, '(', ','),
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
    const isWindows = process.platform === 'win32', file = isWindows ? 'eer.exe' : 'eer';
    const usual = isWindows ? path.join(process.env.LOCALAPPDATA || os.homedir(), 'Eer', 'bin', file) : path.join(os.homedir(), '.local', 'bin', file);
    if (wanted !== 'eer' || !fs.existsSync(usual)) return wanted;
    const isOnPath = (process.env.PATH || '').split(path.delimiter).some(p => p && fs.existsSync(path.join(p, file)));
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

function placeOf(document) {
    const isUntitled = document.isUntitled;
    const folder = isUntitled ? ownFolder : path.dirname(document.uri.fsPath);
    return { folder, name: isUntitled ? 'untitled.eer' : path.basename(document.uri.fsPath) };
}

/// Starts `eer check` with the text as it is in the editor.
function callEer(document, options, done) {
    const { folder, name } = placeOf(document);
    // `./`, so that a name such as `-x.eer` is no option.
    const args = ['check', ...options, '--stdin', './' + name];
    const child = execFile(program(), args, { cwd: folder, timeout: 20000, maxBuffer: 1 << 26 }, done);
    child.stdin.on('error', () => {}); // it may end before it has read everything
    child.stdin.end(document.getText());
    return child;
}

function runCheck(o) {
    const { document } = o;
    const { folder, name } = placeOf(document);
    const child = callEer(document, ['--json'], (error, out, err) => {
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

// ----- help while writing -----

/// Asks `eer` about a place. There is no answer if it is too old, or if nobody waits any more.
function ask(question, document, position, token, more = {}) {
    if (!vscode.workspace.isTrusted || !(document.uri.scheme === 'file' || document.isUntitled)) return undefined;
    return new Promise(done => {
        const options = ['--ask', [question, position.line, position.character, ...(more.values || [])].join(':')];
        if (more.root) options.push('--root', more.root);
        const child = callEer(document, options, (error, out) => {
            try {
                done(error ? undefined : JSON.parse(out) || undefined);
            } catch (e) {
                done(undefined);
            }
        });
        token.onCancellationRequested(() => child.kill());
    });
}

const kinds = {
    argument: 'Property', class: 'Class', constant: 'EnumMember', enum: 'Enum', field: 'Field', function: 'Function',
    interface: 'Interface', keyword: 'Keyword', method: 'Method', struct: 'Struct', type: 'TypeParameter', variable: 'Variable',
};

function described(code, doc) {
    const text = new vscode.MarkdownString();
    if (code) text.appendCodeblock(code, 'eer');
    if (doc) text.appendMarkdown(doc.replace(/</g, '&lt;'));
    return text;
}

async function suggest(document, position, token) {
    const line = document.lineAt(position.line).text;
    const before = line.slice(0, position.character);
    if (/(^|[^:]):$/.test(before)) return undefined; // only `::` comes before a name
    const found = await ask('suggest', document, position, token);
    if (!found) return undefined;
    const after = line.slice(position.character).replace(/^[\p{L}\p{N}_$]*/u, '');
    return found.map(s => {
        const versions = s.detail.split('\n');
        const label = { label: s.name.replace(/ = $/, '') };
        const isFunction = s.kind === 'method' || s.kind === 'function';
        if (isFunction) {
            const start = versions[0].indexOf(s.name + '(');
            label.detail = versions.length > 1 ? `(...) +${versions.length - 1}` : versions[0].slice(start + s.name.length);
            label.description = versions[0].slice(0, start).trim();
        } else if (/^(variable|field|constant|argument)$/.test(s.kind)) {
            const [type, value] = s.detail.split(` ${label.label}`);
            label.description = type;
            if (s.kind === 'argument' && value) label.detail = value; // ` = 100`
        }
        const item = new vscode.CompletionItem(label, vscode.CompletionItemKind[kinds[s.kind]]);
        item.sortText = s.rank + s.name.toLowerCase();
        item.filterText = label.label;
        item.insertText = s.name;
        if (s.detail || s.doc) item.documentation = described(s.detail, s.doc);
        if (s.takes !== null && !/^\s*[(<]/.test(after)) {
            // The cursor goes between the parentheses if something belongs there.
            item.insertText = new vscode.SnippetString().appendText(s.name + '(');
            if (s.takes) item.insertText.appendTabstop(0);
            item.insertText.appendText(')');
            if (s.takes) item.command = { command: 'editor.action.triggerParameterHints', title: '' };
        } else if (s.kind === 'argument') {
            item.command = { command: 'editor.action.triggerSuggest', title: '' };
        }
        return item;
    });
}

async function explain(document, position, token) {
    const found = await ask('explain', document, position, token);
    return found && new vscode.Hover(described(found.text, found.doc), rangeOf(found));
}

async function findDeclaration(document, position, token) {
    const found = await ask('explain', document, position, token);
    if (!found || !found.declared) return undefined;
    return new vscode.Location(uriIn(document, found.declared.file), rangeOf(found.declared));
}

/// The address of a file that is mentioned in an answer about a document.
function uriIn(document, mentioned) {
    const { folder, name } = placeOf(document);
    const file = path.resolve(folder, mentioned);
    return file === path.join(folder, name) ? document.uri : vscode.Uri.file(file);
}

/// Other programs in the folder that is open can use the same thing.
function rootOf(document) {
    const folder = document.isUntitled ? undefined : vscode.workspace.getWorkspaceFolder(document.uri);
    return { root: folder && folder.uri.fsPath };
}

/// Files that `eer` only knows as they were saved.
function otherUnsaved(document) {
    return vscode.workspace.textDocuments.filter(d => d !== document && d.isDirty && !d.isUntitled && /\.(eer|java)$/.test(d.fileName));
}

async function findUses(document, position, context, token) {
    const found = await ask('uses', document, position, token, rootOf(document));
    if (!found) return undefined;
    const unsaved = new Map(otherUnsaved(document).map(d => [d.uri.toString(), d]));
    return found.uses
        .filter(u => context.includeDeclaration || !u.isDeclaration)
        .map(u => new vscode.Location(uriIn(document, u.file), rangeOf(u)))
        .filter(l => {
            const changed = unsaved.get(l.uri.toString());
            return !changed || changed.getText(l.range) === found.name;
        });
}

/// VS Code shows the message of an error next to the name.
async function prepareRename(document, position, token) {
    const found = await ask('uses', document, position, token);
    if (!found) throw new Error('Only a name can be changed here.');
    if (!found.isOwn) throw new Error(`\`${found.name}\` belongs to the standard library, so it has to keep its name.`);
    return { range: rangeOf(found), placeholder: found.name };
}

async function rename(document, position, newName, token) {
    const [unsaved] = otherUnsaved(document);
    if (unsaved) throw new Error(`Save ${path.basename(unsaved.fileName)} first.`);
    if (/[:\s]/.test(newName)) throw new Error(`\`${newName}\` cannot be a name.`);
    const found = await ask('rename', document, position, token, { ...rootOf(document), values: [newName] });
    if (!found) throw new Error('This name cannot be changed.');
    if (found.error) throw new Error(found.error[0].toUpperCase() + found.error.slice(1) + '.');
    const edit = new vscode.WorkspaceEdit();
    for (const c of found.changes) edit.replace(uriIn(document, c.file), rangeOf(c), c.text);
    // A file is called like the class in it.
    for (const f of found.files) edit.renameFile(uriIn(document, f.from), uriIn(document, f.to));
    return edit;
}

async function showCall(document, position, token) {
    const found = await ask('call', document, position, token);
    if (!found || found.signatures.every(s => s.params.length === 0)) return undefined;
    const help = new vscode.SignatureHelp();
    help.signatures = found.signatures.map(s => {
        const signature = new vscode.SignatureInformation(s.text, described('', s.doc));
        signature.parameters = s.params.map(range => new vscode.ParameterInformation(range));
        signature.activeParameter = s.active === null ? s.params.length : s.active;
        return signature;
    });
    help.activeSignature = found.active;
    help.activeParameter = help.signatures[found.active].activeParameter;
    return help;
}

// ----- running -----

/// The program in the editor, after everything is saved.
async function savedProgram() {
    const editor = vscode.window.activeTextEditor;
    if (!editor || editor.document.languageId !== 'eer') return undefined;
    let { document } = editor;
    if (document.isUntitled) {
        const uri = await vscode.workspace.save(document.uri); // asks for a name
        if (!uri) return undefined;
        document = await vscode.workspace.openTextDocument(uri);
    }
    // The program can have other files, which may not be saved either.
    for (const d of vscode.workspace.textDocuments) {
        if (d.isDirty && !d.isUntitled && /\.(eer|java)$/.test(d.fileName) && !await d.save()) return undefined;
    }
    return document.uri.fsPath;
}

async function start(action) {
    const file = await savedProgram();
    if (!file) return;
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

// ----- debugging -----

async function debug() {
    // Not `${file}`: after a stop in another file, a restart has to start the same program.
    const file = await savedProgram();
    const folder = file && vscode.workspace.getWorkspaceFolder(vscode.Uri.file(file));
    if (file) await vscode.debug.startDebugging(folder, { type: 'eer', request: 'launch', name: path.basename(file), program: file });
}

/// F5 works without a file that says how. Otherwise this adds what is missing.
async function configure(folder, wanted) {
    const own = wanted.type ? wanted : { type: 'eer', request: 'launch', name: 'Debug' };
    if (own.program && own.program !== '${file}') return own;
    const file = await savedProgram();
    if (!file) {
        vscode.window.showErrorMessage('Open the .eer file with `main` to debug it.');
        return undefined;
    }
    return { ...own, program: file };
}

function checkConfiguration(folder, own) {
    const program = path.resolve(folder ? folder.uri.fsPath : os.homedir(), own.program);
    const args = typeof own.args === 'string' ? own.args.split(/\s+/).filter(Boolean) : own.args;
    return { ...own, program, args, internalConsoleOptions: own.internalConsoleOptions || 'neverOpen' };
}

function connect() {
    const messages = new vscode.EventEmitter();
    const adapter = new Adapter(program(), m => messages.fire(m));
    return new vscode.DebugAdapterInlineImplementation({
        onDidSendMessage: messages.event,
        handleMessage: m => adapter.handle(m),
        dispose: () => adapter.kill(),
    });
}

module.exports = { activate, deactivate, rename };
