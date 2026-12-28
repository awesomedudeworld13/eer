// Debugs a program the way VS Code does, but without VS Code.
const assert = require('assert');
const { spawn } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { Adapter, Evaluator } = require('../debugger');

const eer = process.env.EER || path.join(__dirname, '../../../target/release/eer');

const source = `record Player(String name, int score) {
    boolean isGood() { return score > 40; }
}
struct Point { int x; int y; }
class Dog {
    static int count;
    String name;
    int[] ages = {3, 4, 5};
    Dog next;
    Dog(String name) { this.name = name; count++; }
    void speak(int times) {
        for (int i = 0; i < times; i++) {
            print(name, i);
        }
    }
}
int sum(int n) {
    if (n == 0) return 0;
    int rest = sum(n - 1);
    return n + rest;
}
void main(String[] args) {
    var players = List.of(new Player("Ada", 36), new Player("Bob", 41));
    var ages = new HashMap<String, Integer>();
    ages["Ada"] = 36;
    Point p = new Point();
    p.x = 7;
    string text = "a\\"b";
    char letter = 'é';
    double half = 0.5;
    Integer none = null;
    var dog = new Dog("Rex");
    int total = 0;
    players.forEach(q -> {
        total += q.score();
    });
    dog.speak(3);
    print(sum(3), total, args.length, half);
    try {
        Integer.parseInt("x");
    } catch (NumberFormatException e) {
        print("caught");
    }
    dog.next.speak(1);
}
`;

/// The part of VS Code: it opens a terminal and collects what it is told.
class Editor {
    constructor(file) {
        this.file = file;
        this.events = [];
        this.output = '';
        this.waiting = [];
        this.answers = new Map();
        this.last = 0;
        this.adapter = new Adapter(eer, m => this.receive(m));
    }
    receive(m) {
        if (m.type === 'response') return this.answers.get(m.request_seq)(m);
        if (m.type === 'event') {
            this.events.push(m);
            return this.waiting.splice(0).forEach(f => f());
        }
        assert.strictEqual(m.command, 'runInTerminal');
        const [program, ...args] = m.arguments.args;
        this.child = spawn(program, args, { cwd: m.arguments.cwd, stdio: ['ignore', 'pipe', 'pipe'] });
        for (const s of [this.child.stdout, this.child.stderr]) s.on('data', d => this.output += d);
        this.ended = new Promise(done => this.child.on('close', done));
        this.adapter.handle({ type: 'response', request_seq: m.seq, success: true, body: {} });
    }
    async ask(command, args) {
        const seq = ++this.last;
        const answer = new Promise(done => this.answers.set(seq, done));
        this.adapter.handle({ seq, type: 'request', command, arguments: args });
        const m = await answer;
        if (!m.success) throw new Error(m.message);
        return m.body;
    }
    async event(name) {
        for (;;) {
            const i = this.events.findIndex(e => e.event === name);
            if (i >= 0) return this.events.splice(i, 1)[0].body;
            await new Promise(done => this.waiting.push(done));
        }
    }
    async start(breakpoints, exceptions = [], args = []) {
        await this.ask('initialize', {});
        await this.ask('launch', { program: this.file, args });
        await this.event('initialized');
        this.lines = (await this.ask('setBreakpoints', { source: { path: this.file }, breakpoints })).breakpoints;
        await this.ask('setExceptionBreakpoints', { filters: exceptions });
        await this.ask('configurationDone');
    }
    /// Waits until the program stops, and returns the line and the calls.
    async stopped(reason) {
        const e = await this.event('stopped');
        assert.strictEqual(e.reason, reason);
        this.thread = e.threadId;
        const { stackFrames } = await this.ask('stackTrace', { threadId: e.threadId });
        this.frame = stackFrames[0].id;
        this.calls = stackFrames.map(f => `${f.name}:${f.line}`);
        assert.strictEqual(stackFrames[0].source.path, this.file);
        return this.calls[0];
    }
    async values(ref, more) {
        const { variables } = await this.ask('variables', { variablesReference: ref, ...more });
        return Object.fromEntries(variables.map(v => [v.name, v]));
    }
    async evaluate(expression) {
        return (await this.ask('evaluate', { expression, frameId: this.frame, context: 'hover' })).result;
    }
}

const line = text => source.slice(0, source.indexOf(text)).split('\n').length;

const steps = {
    async 'stopping and stepping'(file) {
        const e = new Editor(file);
        await e.start([{ line: line('print(name, i)') }, { line: line('int total = 0') - 0 }, { line: 999 }], [], ['a', 'b c']);
        assert.deepStrictEqual(e.lines.map(b => b.verified), [true, true, false]);
        assert.strictEqual(await e.stopped('breakpoint'), `main:${line('int total')}`);

        const { scopes } = await e.ask('scopes', { frameId: e.frame });
        assert.deepStrictEqual(scopes.map(s => s.name), ['Variables', 'Outside of Functions']);
        const all = await e.values(scopes[0].variablesReference);
        const shown = name => `${all[name].type} ${all[name].value}`;
        assert.strictEqual(shown('args'), 'String[] String[2]');
        assert.match(shown('players'), /\[Player\[name=Ada, score=36\], Player\[name=Bob, score=41\]\]/);
        assert.strictEqual(shown('text'), 'string "a\\"b"');
        assert.strictEqual(shown('letter'), "char 'é'");
        assert.strictEqual(shown('half'), 'double 0.5');
        assert.strictEqual(shown('none'), 'Integer null');
        assert(!all.total, 'it has no value yet');
        assert.strictEqual((await e.values(all.players.variablesReference, { start: 1, count: 1 }))['[1]'].value, 'Player[name=Bob, score=41]');
        assert.strictEqual((await e.values(all.ages.variablesReference)).Ada.value, '36');
        assert.strictEqual((await e.values(all.p.variablesReference)).x.value, '7');
        const dog = await e.values(all.dog.variablesReference);
        assert.strictEqual(dog.name.value, '"Rex"');
        assert.strictEqual(dog.ages.evaluateName, 'dog.ages');
        assert.strictEqual((await e.values(dog.ages.variablesReference))['[2]'].evaluateName, 'dog.ages[2]');
        assert.strictEqual((await e.values(scopes[1].variablesReference))['Dog.count'].value, '1');

        const set = await e.ask('setVariable', { variablesReference: scopes[0].variablesReference, name: 'half', value: '2.25' });
        assert.strictEqual(set.value, '2.25');
        await assert.rejects(e.ask('setVariable', { variablesReference: scopes[0].variablesReference, name: 'half', value: 'x' }), /cannot be changed/);
        const answers = {
            'dog.ages[1] + 1': '5', 'players[0].score': '36', 'players.get(1).name()': '"Bob"', 'players.size() == 2 && !false': 'true',
            'dog.name + letter': '"Rexé"', 'half * 2': '4.5', '7 / 2 - 1': '2', 'dog.next == null || dog.next.name == "x"': 'true',
            'Dog.count': '1', 'dog.name.length()': '3', 'letter == \'é\'': 'true', 'ages': '{Ada=36}', 'none == null': 'true',
        };
        for (const [text, answer] of Object.entries(answers)) assert.strictEqual(await e.evaluate(text), answer, text);
        for (const text of ['nothing', '1 +', 'dog.fly()', 'dog.next.name', '1 / 0', 'players[5]']) await assert.rejects(e.evaluate(text), Error, text);

        await e.ask('next', { threadId: e.thread });
        assert.strictEqual(await e.stopped('step'), `main:${line('players.forEach')}`);
        await e.ask('stepIn', { threadId: e.thread });
        assert.strictEqual(await e.stopped('step'), `lambda:${line('total += q')}`);
        assert.strictEqual(await e.evaluate('q.name'), '"Ada"');
        await e.ask('stepOut', { threadId: e.thread });
        await e.stopped('step');
        await e.ask('continue', { threadId: e.thread });
        assert.strictEqual(await e.stopped('breakpoint'), `Dog.speak:${line('print(name, i)')}`);
        assert.deepStrictEqual(e.calls.slice(1), [`main:${line('dog.speak(3)')}`]);
        assert.strictEqual(await e.evaluate('name'), '"Rex"', 'a field without `this`');
        await e.ask('disconnect');
        await e.ended;
    },
    async 'conditions, messages and exceptions'(file) {
        const e = new Editor(file);
        await e.start([
            { line: line('print(name, i)'), condition: 'i == 1' },
            { line: line('return n + rest'), logMessage: 'n is {n}, {this}' },
            { line: line('int rest'), hitCondition: '3' },
        ], ['uncaught']);
        await e.stopped('breakpoint');
        assert.strictEqual(await e.evaluate('i'), '1');
        await e.ask('continue', {});
        await e.stopped('breakpoint');
        assert.strictEqual(await e.evaluate('n'), '1');
        assert.strictEqual(e.calls.length, 4);
        // A breakpoint that only writes something does not end a step.
        await e.ask('stepOut', { threadId: e.thread });
        assert.strictEqual(await e.stopped('step'), `sum:${line('return n + rest')}`);
        assert.strictEqual(await e.evaluate('n'), '2');
        await e.ask('continue', {});
        assert.strictEqual(await e.stopped('exception'), `main:${line('dog.next.speak')}`, 'and not at the one that is caught');
        assert.strictEqual((await e.ask('exceptionInfo', {})).exceptionId, 'NullPointerException');
        await e.ask('continue', {});
        assert.strictEqual((await e.event('exited')).exitCode, 1);
        await e.event('terminated');
        await e.ended;
        assert.strictEqual((await e.event('output')).output, 'n is 1, {there is no `this` here}\n');
        assert.match(e.output, /^Rex 0\nRex 1\nRex 2\n6 77 0 0\.5\ncaught\n[^]*NullPointerException/);
    },
    async 'pausing and changes while the program runs'(file) {
        const text = 'int rounds = 0;\nvoid main() {\n    var t = new Thread(() -> { while (true) Thread.sleep(1); });\n    t.start();\n    while (true) {\n        rounds++;\n    }\n}\n';
        fs.writeFileSync(file, text);
        const e = new Editor(file);
        await e.start([]);
        await new Promise(done => setTimeout(done, 200));
        await e.ask('pause', {});
        await e.stopped('pause');
        assert.strictEqual((await e.ask('threads')).threads.length, 2);
        assert(Number(await e.evaluate('rounds')) > 100);
        await e.ask('continue', {});
        await e.ask('setBreakpoints', { source: { path: file }, breakpoints: [{ line: 6 }] });
        await e.stopped('breakpoint');
        await e.ask('terminate');
        await e.event('terminated');
        await e.ended;
    },
    async 'a program with mistakes'(file) {
        fs.writeFileSync(file, 'void main() { oops(); }');
        const e = new Editor(file);
        await assert.rejects(e.start([]), /could not be compiled/);
        await e.event('terminated');
        await e.ended;
        assert.match(e.output, /oops/);
    },
    async 'an old compiler'(file) {
        const e = new Editor(file);
        e.adapter.eer = 'false';
        await assert.rejects(e.start([]), /too old/);
        e.adapter.eer = '/no/such/eer';
        await assert.rejects(e.start([]), /not found/);
        assert.strictEqual((await new Evaluator('1 + 2 * 3', {}).run()).value, 7n);
    },
};

async function main() {
    const folder = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'eer debug '))); // with spaces
    const limit = setTimeout(() => { throw new Error('this takes too long'); }, 100000);
    try {
        for (const [name, step] of Object.entries(steps)) {
            const file = path.join(folder, 'main.eer');
            fs.writeFileSync(file, source);
            await step(file);
            console.log(`ok: ${name}`);
        }
    } finally {
        fs.rmSync(folder, { recursive: true, force: true, maxRetries: 10 });
        clearTimeout(limit);
    }
}

main().catch(e => { console.error(e); process.exit(1); });
