// Counts words, and groups them.
const text = `the quick brown fox jumps over the lazy dog
and the dog barks at the fox while the cat sleeps`;
const count = {};
for (const word of text.replaceAll("\n", " ").split(" ")) count[word] = (count[word] ?? 0) + 1;
const often = Object.entries(count).filter(([, n]) => n > 1).sort(([a, x], [b, y]) => y - x || (a < b ? -1 : 1));
for (const [word, n] of often) print(word.padEnd(6), "#".repeat(n), n);
const lengths = new Map();
for (const word of Object.keys(count)) {
    if (!lengths.has(word.length)) lengths.set(word.length, []);
    lengths.get(word.length).push(word);
}
for (const [length, words] of [...lengths].sort((a, b) => a[0] - b[0])) print(length, words.sort().join(", "));
print(JSON.stringify({ count, longest: Object.keys(count).reduce((a, b) => b.length > a.length ? b : a), none: null, f: () => 1 }, null, 2));
