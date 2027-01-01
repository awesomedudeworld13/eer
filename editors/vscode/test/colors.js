// The colors of a sample, and whether the grammar gets through every program of the repository.
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const oniguruma = require('vscode-oniguruma');
const { Registry, parseRawGrammar, INITIAL } = require('vscode-textmate');

const root = path.join(__dirname, '../../..');

/// [text, a part of its innermost scope]
const samples = {
    'void main() { print("a\\n", 1.5); }': [['void', 'primitive'], ['main', 'function'], ['print', 'function'], ['a', 'string.quoted.double'], ['\\n', 'escape'], ['1.5', 'numeric']],
    'class Dog extends Animal {': [['class', 'type.class'], ['Dog', 'entity.name.type'], ['extends', 'modifier'], ['Animal', 'entity.name.type']],
    'record P(int x, String s = "") {}': [['record', 'type.class'], ['P', 'entity.name.type'], ['int', 'primitive'], ['x', 'variable'], ['s', 'variable.other']],
    'int record = 1; record++;': [['record', 'variable.other']],
    'var m = new XGBoost(rounds=200, loss = (y, p) -> y - p);': [['var', 'primitive'], ['m', 'variable'], ['new', 'operator.new'], ['XGBoost', 'entity.name.type'], ['rounds', 'variable.parameter'], ['200', 'numeric'], ['loss', 'variable.parameter'], ['->', 'arrow']],
    'f(a == b, r -> { x = 5; });': [['a', 'variable.other'], ['r', 'parameter.lambda'], ['x', 'variable.other']],
    'for (auto& p : players) p.hp -= 0x1F_FFL;': [['auto', 'primitive'], ['p', 'variable.other'], ['0x1F_FFL', 'numeric.hex']],
    'int auto = 3; string s; bigint b = 5;': [['auto', 'variable.other'], ['string', 'primitive'], ['bigint', 'primitive']],
    'unsafe { *p = (byte) \'x\'; asm("nop"); }': [['unsafe', 'unsafe'], ['byte', 'primitive'], ['x', 'string.quoted.single'], ['asm', 'keyword']],
    '@Name("a") int a; // done': [['Name', 'annotation'], ['// done', 'comment.line']],
    '/// Doc': [['/// Doc', 'documentation']],
    'import java.util.*;': [['import', 'import'], ['java.util.*', 'namespace']],
    'x = Color.RED + MAX_SIZE + 1e-5 + .5 + 5..2;': [['Color', 'type'], ['RED', 'constant'], ['MAX_SIZE', 'constant'], ['1e-5', 'numeric'], ['.5', 'numeric']],
    'Json operator[](int i) { return this; }': [['operator', 'operator'], ['return', 'control'], ['this', 'variable.language']],
    'list.forEach(System.out::println);': [['forEach', 'function'], ['println', 'function']],
    'Thread.yield(); yield x;': [['yield', 'control']],
    'bigint? b = find([1, 2]) ?? 3;': [['bigint', 'primitive'], ['?', 'operator'], ['b', 'variable.other'], ['find', 'function'], ['??', 'operator'], ['3', 'numeric']],
    'a?.name.size() ??= b;': [['?.', 'operator'], ['size', 'function'], ['??=', 'operator']],
    'x == 1 within 0.1; int within = 3;': [['within', 'operator'], ['0.1', 'numeric']],
    'print(each names.length()); int each = 3;': [['each', 'operator'], ['length', 'function']],
    'memo (int) -> long f = n -> n; memo(3);': [['memo', 'modifier'], ['f', 'variable']],
    's .= trim();': [['.=', 'operator'], ['trim', 'function']],
    'repeat (3) go(); repeat(4);': [['repeat', 'control'], ['go', 'function']],
    'text.repeat(3) + x': [['repeat', 'function']],
    '"never closed': [['never closed', 'string']],
    'int after = 1;': [['int', 'primitive']],
};

async function main() {
    const wasm = fs.readFileSync(require.resolve('vscode-oniguruma/release/onig.wasm')).buffer;
    await oniguruma.loadWASM(wasm);
    const file = path.join(__dirname, '../syntaxes/eer.tmLanguage.json');
    const registry = new Registry({
        onigLib: Promise.resolve({
            createOnigScanner: p => new oniguruma.OnigScanner(p),
            createOnigString: s => new oniguruma.OnigString(s),
        }),
        loadGrammar: async () => parseRawGrammar(fs.readFileSync(file, 'utf8'), file),
    });
    const grammar = await registry.loadGrammar('source.eer');

    for (const [line, expected] of Object.entries(samples)) {
        const tokens = grammar.tokenizeLine(line, INITIAL).tokens
            .map(t => ({ text: line.slice(t.startIndex, t.endIndex).trim(), scope: t.scopes.at(-1) }));
        for (const [text, scope] of expected) {
            assert(tokens.some(t => t.text === text && t.scope.includes(scope)),
                `${line}\n  "${text}" should be ${scope}:\n${tokens.map(t => `    "${t.text}" ${t.scope}`).join('\n')}`);
        }
    }

    // At the end of each program, every comment, string and bracket is closed again.
    let count = 0;
    for (const folder of ['std', 'examples', 'tests/run', 'tests/java', 'bench']) {
        for (const name of fs.readdirSync(path.join(root, folder), { recursive: true })) {
            if (!/\.(eer|java)$/.test(name)) continue;
            let state = INITIAL;
            const lines = fs.readFileSync(path.join(root, folder, name), 'utf8').split('\n');
            lines.forEach((line, i) => {
                const result = grammar.tokenizeLine(line, state, 2000);
                assert(!result.stoppedEarly, `${name}:${i + 1} takes too long`);
                state = result.ruleStack;
            });
            assert.strictEqual(state.depth, 1, `${folder}/${name}: something is still open at the end`);
            count++;
        }
    }
    console.log(`colors: ${Object.keys(samples).length} samples and ${count} programs are right`);
}

main().catch(e => { console.error(e.message); process.exit(1); });
