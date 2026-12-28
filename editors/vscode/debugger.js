// Lets VS Code debug programs. The program itself knows its statements and variables (see runtime/debug.c);
// this file translates between it and the Debug Adapter Protocol.
const { execFile } = require('child_process');
const crypto = require('crypto');
const fs = require('fs');
const net = require('net');
const os = require('os');
const path = require('path');

const filters = [
    { filter: 'uncaught', label: 'Uncaught Exceptions', description: 'Stops where an exception is thrown that nothing catches', default: true },
    { filter: 'all', label: 'All Exceptions', description: 'Stops wherever an exception is thrown', default: false },
];

/// Windows does not tell `C:` from `c:`.
const sameFile = file => process.platform === 'win32' ? file.toLowerCase() : file;

class Adapter {
    /// `send` passes a message to VS Code. `eer` is the path of the compiler.
    constructor(eer, send) {
        this.eer = eer;
        this.send = send;
        this.sequence = 0;
        this.questions = new Map(); // to VS Code
        this.commands = new Map(); // to the program
        this.number = 0;
        this.breakpoints = new Map(); // by file, and then by line
        this.names = new Map(); // how to write a value in code, by its number
        this.globals = 0;
    }

    // ----- VS Code -----

    async handle(message) {
        if (message.type === 'response') {
            this.questions.get(message.request_seq)?.(message);
            this.questions.delete(message.request_seq);
            return;
        }
        if (message.type !== 'request') return;
        const answer = { type: 'response', request_seq: message.seq, command: message.command, success: true };
        try {
            if (!requests[message.command]) throw new Error(`"${message.command}" is not possible`);
            answer.body = await requests[message.command].call(this, message.arguments || {});
        } catch (e) {
            Object.assign(answer, { success: false, message: e.message, body: { error: { id: 1, format: e.message.replace(/[{}]/g, ''), showUser: message.command === 'launch' } } });
        }
        this.tell(answer);
        if (message.command === 'launch' && answer.success) this.event('initialized');
        if (message.command === 'launch' && !answer.success) this.end();
    }

    tell(message) {
        this.send({ seq: ++this.sequence, ...message });
    }
    event(event, body) {
        this.tell({ type: 'event', event, body });
    }
    request(command, args) {
        return new Promise((done, fail) => {
            this.questions.set(this.sequence + 1, m => m.success ? done(m.body) : fail(new Error(m.message)));
            this.tell({ type: 'request', command, arguments: args });
        });
    }

    end() {
        if (this.hasEnded) return;
        this.hasEnded = true;
        for (const [, { fail }] of this.commands) fail(new Error('the program has ended'));
        this.commands.clear();
        this.socket?.destroy();
        this.server?.close();
        if (this.folder) fs.rmSync(this.folder, { recursive: true, force: true });
        this.event('terminated');
    }

    /// Stops the program, if it still runs.
    kill() {
        if (this.process && !this.hasEnded) {
            try {
                process.kill(this.process);
            } catch (e) { /* it has just ended */ }
        }
        this.end();
    }

    // ----- the program -----

    /// Starts the program in a terminal and waits until it is compiled.
    async start({ program, args = [], cwd = path.dirname(program), env, noDebug }) {
        await this.checkVersion();
        this.program = program;
        this.cwd = cwd;
        this.noDebug = noDebug;
        let address;
        if (process.platform === 'win32') {
            address = `\\\\.\\pipe\\eer-debug-${crypto.randomUUID()}`;
        } else {
            this.folder = fs.mkdtempSync(path.join(os.tmpdir(), 'eer-debug-')); // only this user can open it
            address = path.join(this.folder, 'socket');
        }
        const connected = new Promise((done, fail) => {
            this.server = net.createServer(done);
            this.server.on('error', fail);
        });
        await new Promise(done => this.server.listen(address, done));
        await this.request('runInTerminal', {
            kind: 'integrated', title: path.basename(program), cwd, env,
            args: [this.eer, 'debug', '--socket', address, program, ...args.map(String)],
        });
        this.socket = await connected;
        this.server.close();
        const ready = new Promise((done, fail) => {
            this.isReady = done;
            this.socket.on('close', () => {
                fail(new Error('The program could not be compiled. The terminal shows why.'));
                if (this.process) this.end();
            });
        });
        this.socket.on('error', () => {});
        this.socket.setEncoding('utf8');
        let rest = '';
        this.socket.on('data', text => {
            const lines = (rest + text).split('\n');
            rest = lines.pop();
            for (const line of lines) this.receive(JSON.parse(line));
        });
        await ready;
    }

    async checkVersion() {
        const { error, text } = await new Promise(done => execFile(this.eer, ['debug'], { timeout: 10000 }, (error, out, text) => done({ error, text })));
        if (error?.code === 'ENOENT') throw new Error('The program `eer` was not found. The setting "eer.path" can say where it is.');
        if (!/--socket/.test(text)) throw new Error('This `eer` is too old for the debugger. Please install the current one.');
    }

    command(...words) {
        return new Promise((done, fail) => {
            if (!this.socket || this.hasEnded) return fail(new Error('the program does not run'));
            const id = ++this.number;
            this.commands.set(id, { done, fail });
            this.socket.write([id, ...words].map(w => String(w).replace(/[\t\n]/g, ' ')).join('\t') + '\n');
        });
    }

    receive(message) {
        if (message.id) {
            const { done, fail } = this.commands.get(message.id);
            this.commands.delete(message.id);
            if (message.error) fail(new Error(message.error));
            else done(message);
        } else if (message.event === 'ready') {
            this.process = message.process;
            this.isReady();
        } else if (message.event === 'exited') {
            this.event('exited', { exitCode: message.code });
            this.end();
        } else if (message.event === 'stopped') {
            this.stop(message).catch(() => {});
        }
    }

    async stop({ reason, thread, inAnyCase, exception }) {
        this.names.clear();
        this.exception = exception;
        if (reason === 'breakpoint') {
            const { frames: [top], globals } = await this.command('stack', thread, 0, 1);
            this.globals = globals;
            const wanted = await this.wants(top);
            if (!wanted && !inAnyCase) return this.command('resume');
            if (!wanted) reason = 'step';
        }
        this.event('stopped', {
            reason, threadId: thread, allThreadsStopped: true,
            ...exception && { description: 'Exception', text: exception.value },
        });
    }

    /// Whether the program should stop at a breakpoint: a condition has to hold, and some only write a message.
    async wants(frame) {
        const b = this.breakpoints.get(sameFile(this.fileOf(frame)))?.get(frame.line);
        if (!b) return true;
        try {
            if (b.condition && (await this.evaluate(b.condition, frame.ref)).value !== true) return false;
            b.hits++;
            if (b.hitCondition) {
                const [, how, count] = /^\s*(==|=|>=|>|<=|<|%)?\s*(\d+)\s*$/.exec(b.hitCondition) || [];
                if (!count) throw new Error(`"${b.hitCondition}" is no number of hits, like \`5\`, \`> 5\` or \`% 5\``);
                const n = Number(count);
                const holds = { '==': b.hits === n, '=': b.hits === n, '>=': b.hits >= n, '>': b.hits > n, '<=': b.hits <= n, '<': b.hits < n, '%': b.hits % n === 0 };
                if (!holds[how || '==']) return false;
            }
        } catch (e) {
            // It is better to stop than to hide the mistake.
            this.write(`Breakpoint in line ${frame.line}: ${e.message}`);
            return true;
        }
        if (!b.logMessage) return true;
        let text = '';
        for (const part of b.logMessage.split(/(\{[^{}]*\})/)) {
            if (!/^\{.*\}$/.test(part)) text += part;
            else text += await this.evaluate(part.slice(1, -1), frame.ref).then(v => shown(v, true), e => `{${e.message}}`);
        }
        this.write(text);
        return false;
    }

    write(text) {
        this.event('output', { category: 'console', output: text + '\n' });
    }

    fileOf(frame) {
        return path.resolve(this.cwd, frame.file);
    }

    // ----- values -----

    async values(ref, from = 0, count = 0) {
        return (await this.command('values', ref, from, count)).values;
    }

    async evaluate(text, frame) {
        return new Evaluator(text, {
            find: async name => {
                const locals = await this.values(frame);
                const find = list => list.find(v => v.name === name);
                if (find(locals)) return find(locals);
                const own = find(await this.members(locals.find(v => v.name === 'this')));
                if (own) return own;
                const globals = this.globals ? await this.values(this.globals) : [];
                return find(globals) || globals.find(v => v.name.endsWith('.' + name));
            },
            global: async name => this.globals && (await this.values(this.globals)).find(v => v.name === name),
            members: v => this.members(v),
            element: async (v, i) => (await this.values(v.ref, i, 1)).find(e => e.name === `[${i}]`),
        }).run();
    }

    members(v) {
        return v?.ref && !v.indexed ? this.values(v.ref) : [];
    }

    /// A value for VS Code, and how to write it in code.
    variable(v, name) {
        if (v.ref && name) this.names.set(v.ref, name);
        const isLarge = v.indexed > 0;
        return {
            type: v.type, variablesReference: v.ref || 0,
            ...isLarge && { indexedVariables: v.indexed }, ...v.ref && !isLarge && { namedVariables: v.named },
        };
    }
}

const requests = {
    initialize() {
        return {
            supportsConfigurationDoneRequest: true, supportsConditionalBreakpoints: true, supportsHitConditionalBreakpoints: true,
            supportsLogPoints: true, supportsEvaluateForHovers: true, supportsSetVariable: true, supportsTerminateRequest: true,
            supportsExceptionInfoRequest: true, supportsDelayedStackTraceLoading: true, exceptionBreakpointFilters: filters,
        };
    },
    async launch(args) {
        await this.start(args);
    },
    async configurationDone() {
        await this.command('run');
    },
    async setBreakpoints({ source, breakpoints = [] }) {
        const all = new Map();
        const wanted = this.noDebug ? [] : breakpoints;
        const { lines } = await this.command('break', source.path, ...wanted.map(b => b.line));
        this.breakpoints.set(sameFile(path.resolve(source.path)), all);
        return {
            breakpoints: breakpoints.map((b, i) => {
                if (!lines[i]) return { verified: false, message: 'No code of the running program comes after this line' };
                all.set(lines[i], { ...b, hits: 0 });
                return { verified: true, line: lines[i] };
            }),
        };
    },
    async setExceptionBreakpoints({ filters }) {
        await this.command('throws', ...this.noDebug ? [] : filters);
    },
    async threads() {
        return { threads: (await this.command('threads')).threads };
    },
    async stackTrace({ threadId, startFrame = 0, levels = 0 }) {
        const { frames, total, globals } = await this.command('stack', threadId, startFrame, levels);
        this.globals = globals;
        return {
            totalFrames: total,
            stackFrames: frames.map(f => {
                const file = this.fileOf(f);
                return { id: f.ref, name: f.name, line: f.line, column: f.column, source: { name: path.basename(file), path: file } };
            }),
        };
    },
    scopes({ frameId }) {
        this.names.set(frameId, '');
        this.names.set(this.globals, '');
        const scopes = [{ name: 'Variables', presentationHint: 'locals', variablesReference: frameId, expensive: false }];
        if (this.globals) scopes.push({ name: 'Outside of Functions', variablesReference: this.globals, expensive: false });
        return { scopes };
    },
    async variables({ variablesReference: ref, start, count, filter }) {
        const whole = this.names.get(ref);
        const values = await this.values(ref, filter === 'named' ? 0 : start, filter === 'named' ? 0 : count);
        return {
            variables: values.map(v => {
                let name;
                if (whole === '') name = v.name;
                else if (whole && v.name[0] === '[') name = whole + v.name;
                else if (whole && /^[\p{L}_$][\p{L}\p{N}_$]*$/u.test(v.name)) name = `${whole}.${v.name}`;
                return { name: v.name, value: v.value, ...name && { evaluateName: name }, ...this.variable(v, name) };
            }),
        };
    },
    async setVariable({ variablesReference, name, value }) {
        const v = await this.command('change', variablesReference, name, value.trim());
        return { value: v.value, ...this.variable(v) };
    },
    async evaluate({ expression, frameId, context }) {
        if (!frameId) throw new Error('the program has not stopped');
        const v = await this.evaluate(expression, frameId);
        return { result: shown(v, context === 'clipboard'), ...this.variable(v, expression) };
    },
    exceptionInfo() {
        const { type, value } = this.exception || { type: 'Exception', value: '' };
        return { exceptionId: type, description: value, breakMode: 'always' };
    },
    async continue() {
        await this.command('go');
        return { allThreadsContinued: true };
    },
    async next({ threadId }) {
        await this.command('over', threadId);
    },
    async stepIn({ threadId }) {
        await this.command('into', threadId);
    },
    async stepOut({ threadId }) {
        await this.command('out', threadId);
    },
    async pause() {
        await this.command('pause');
    },
    terminate() {
        this.kill();
    },
    disconnect() {
        this.kill();
    },
};

// ----- expressions -----

/// The text of a value. Without quotes, it can stand in a message.
function shown(v, plain) {
    if (plain && /^(char|Character)$/.test(v.type)) return String.fromCodePoint(Number(v.value));
    if (v.text !== undefined) return v.text;
    if (plain && typeof v.value === 'string' && v.type === 'String') return v.value;
    return typeof v.value === 'string' && v.type === 'String' ? JSON.stringify(v.value) : String(v.value);
}

/// Works out what somebody wants to know, or the condition of a breakpoint: variables, their fields and
/// elements, numbers, texts, and what the operators of the language make of them. It calls nothing, but for the
/// methods that only tell what is there: `size()`, `length()`, `isEmpty()`, `equals(...)` and those of records.
class Evaluator {
    constructor(text, program) {
        this.program = program;
        this.at = 0;
        const pattern = /\s*(?:(\d[\d_]*(?:\.\d+)?(?:[eE][-+]?\d+)?[LlFfDd]?)|([\p{L}_$][\p{L}\p{N}_$]*)|("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')|(&&|\|\||[=!<>]=|[-+*/%<>!()[\].,])|(\S))/uy;
        this.tokens = [];
        for (let m; pattern.lastIndex < text.trimEnd().length && (m = pattern.exec(text));) {
            if (m[5]) throw new Error(`\`${m[5]}\` does not work here`);
            this.tokens.push({ number: m[1], name: m[2], text: m[3], sign: m[4], all: m[0].trim() });
        }
    }

    async run() {
        const result = this.either();
        if (this.at < this.tokens.length) throw new Error(`\`${this.tokens[this.at].all}\` does not work here`);
        return result();
    }

    next(...signs) {
        const sign = this.tokens[this.at]?.sign;
        if (!signs.includes(sign)) return undefined;
        this.at++;
        return sign;
    }
    need(sign) {
        if (!this.next(sign)) throw new Error(`\`${sign}\` is missing`);
    }

    // Each of these reads a part of the text and returns a function that works it out, because
    // `dog != null && dog.age > 3` must not look for the age of nothing.

    either() {
        let a = this.both();
        while (this.next('||')) {
            const [left, right] = [a, this.both()];
            a = async () => made(truth(await left()) || truth(await right()));
        }
        return a;
    }
    both() {
        let a = this.compare();
        while (this.next('&&')) {
            const [left, right] = [a, this.compare()];
            a = async () => made(truth(await left()) && truth(await right()));
        }
        return a;
    }
    binary(part, signs, work) {
        let a = part();
        for (let sign; (sign = this.next(...signs));) {
            const [left, how, right] = [a, sign, part()];
            a = async () => work(how, await left(), await right());
        }
        return a;
    }
    compare() {
        return this.binary(() => this.sum(), ['==', '!=', '<', '<=', '>', '>='], (sign, a, b) => {
            if (sign === '==' || sign === '!=') return made(same(a, b) === (sign === '=='));
            const [x, y] = [number(a), number(b)];
            return made(sign === '<' ? x < y : sign === '<=' ? x <= y : sign === '>' ? x > y : x >= y);
        });
    }
    sum() {
        return this.binary(() => this.product(), ['+', '-'], (sign, a, b) => {
            const isText = a.type === 'String' || b.type === 'String';
            return sign === '+' && isText ? made(shown(a, true) + shown(b, true)) : calculate(sign, a, b);
        });
    }
    product() {
        return this.binary(() => this.sign(), ['*', '/', '%'], calculate);
    }
    sign() {
        const sign = this.next('!', '-');
        if (!sign) return this.member();
        const a = this.sign();
        return async () => sign === '!' ? made(!truth(await a())) : made(-number(await a()));
    }

    member() {
        let v = this.first();
        for (;;) {
            const of = v;
            if (this.next('[')) {
                const index = this.either();
                this.need(']');
                v = async () => this.element(await of(), await index());
            } else if (this.next('.')) {
                const { name } = this.tokens[this.at++] || {};
                if (!name) throw new Error('a name is missing after `.`');
                const isCall = !!this.next('(');
                const argument = isCall && !this.next(')') ? this.either() : undefined;
                if (argument) this.need(')');
                v = async () => this.named(await of(), name, isCall, argument && await argument());
            } else {
                return v;
            }
        }
    }

    async element(v, index) {
        const i = Number(number(index));
        const found = v.ref && v.indexed && i >= 0 ? await this.program.element(v, i) : undefined;
        if (!found) throw new Error(`there is no element ${i}`);
        return convert(found);
    }

    async named(v, name, isCall, argument) {
        if (v.className) {
            const found = isCall ? undefined : await this.program.global(`${v.className}.${name}`);
            if (!found) throw new Error(`there is no \`${v.className}.${name}\``);
            return convert(found);
        }
        if (v.value === null) throw new Error(`\`${name}\` does not work on null`);
        if (argument && name === 'equals') return made(same(v, argument));
        if (argument && name === 'get' && v.indexed) return this.element(v, argument);
        if (argument) throw new Error(`the debugger cannot call \`${name}\``);
        const length = v.type === 'String' ? [...v.value].length : v.indexed !== undefined ? v.indexed : undefined;
        if (length !== undefined && (name === 'length' || name === 'size')) return made(BigInt(length));
        if (length !== undefined && isCall && name === 'isEmpty') return made(length === 0);
        if (isCall && name === 'size' && !v.ref) return made(0n); // an empty list
        if (isCall && name === 'isEmpty' && !v.ref) return made(true);
        const found = (await this.program.members(v)).find(f => f.name === name);
        if (!found) throw new Error(isCall ? `the debugger cannot call \`${name}\`` : `there is no \`${name}\` in ${v.type}`);
        return convert(found);
    }

    first() {
        const token = this.tokens[this.at++];
        if (!token) throw new Error('something is missing at the end');
        if (token.sign === '(') {
            const v = this.either();
            this.need(')');
            return v;
        }
        if (token.number) {
            const digits = token.number.replace(/[_LlFfDd]/g, '');
            const v = made(/[.eEfFdD]/.test(token.number) ? Number(digits) : BigInt(digits));
            return async () => v;
        }
        if (token.text) {
            const text = unquote(token.text);
            return async () => token.text[0] === '"' ? made(text) : { type: 'char', value: BigInt(text.codePointAt(0)), text: `'${text}'` };
        }
        if (!token.name) throw new Error(`\`${token.all}\` does not work here`);
        const constants = { true: true, false: false, null: null };
        if (Object.hasOwn(constants, token.name)) return async () => made(constants[token.name]);
        const isBeforeDot = this.tokens[this.at]?.sign === '.';
        return async () => {
            const found = await this.program.find(token.name);
            if (found) return convert(found);
            if (isBeforeDot) return { className: token.name }; // `Dog.count`
            throw new Error(`there is no \`${token.name}\` here`);
        };
    }
}

const unquote = text => text.slice(1, -1).replace(/\\(u[\da-fA-F]{4}|.)/g, (_, c) => c.length > 1
    ? String.fromCharCode(parseInt(c.slice(1), 16)) : { n: '\n', t: '\t', r: '\r', 0: '\0' }[c] || c);

/// A value of the program, to calculate with.
function convert(v) {
    if (v.value === 'null') return { ...v, text: 'null', value: null };
    if (/^(byte|short|int|long|ubyte|ushort|uint|ulong|Byte|Short|Integer|Long)$/.test(v.type)) return { ...v, text: v.value, value: BigInt(v.value) };
    if (/^(float|double|Float|Double)$/.test(v.type)) return { ...v, text: v.value, value: Number(v.value) };
    if (/^(boolean|Boolean)$/.test(v.type)) return { ...v, value: v.value === 'true' };
    if (/^(char|Character)$/.test(v.type)) {
        const text = v.value[0] === "'" ? unquote(v.value) : v.value;
        return { ...v, text: `'${text}'`, value: BigInt(text.codePointAt(0)) };
    }
    if (v.type === 'String' || v.type === 'string') return { ...v, type: 'String', text: undefined, value: unquote(v.value) };
    return { ...v, text: v.value };
}

function made(value) {
    const type = { bigint: 'int', number: 'double', boolean: 'boolean', string: 'String' }[typeof value] || 'null';
    const text = type === 'double' && Number.isInteger(value) ? value.toFixed(1) : undefined;
    return { type, value, text };
}

function number(v) {
    if (typeof v.value === 'bigint' || typeof v.value === 'number') return v.value;
    throw new Error(`${shown(v)} is no number`);
}
function truth(v) {
    if (typeof v.value === 'boolean') return v.value;
    throw new Error(`${shown(v)} is neither true nor false`);
}
function same(a, b) {
    return typeof a.value === 'bigint' && typeof b.value === 'number' || typeof a.value === 'number' && typeof b.value === 'bigint'
        ? Number(a.value) === Number(b.value) : a.value === b.value;
}
function calculate(sign, a, b) {
    let [x, y] = [number(a), number(b)];
    if (typeof x !== typeof y) [x, y] = [Number(x), Number(y)];
    if (y === 0n && (sign === '/' || sign === '%')) throw new Error('/ by zero');
    return made(sign === '+' ? x + y : sign === '-' ? x - y : sign === '*' ? x * y : sign === '/' ? x / y : x % y);
}

module.exports = { Adapter, Evaluator };
