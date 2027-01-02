// In how many ways can n queens stand on a board without attacking each other?
function queens(n) {
    const columns = new Set(), up = new Set(), down = new Set();
    function place(row) {
        if (row === n) return 1;
        let ways = 0;
        for (let c = 0; c < n; c++) {
            if (columns.has(c) || up.has(row + c) || down.has(row - c)) continue;
            columns.add(c); up.add(row + c); down.add(row - c);
            ways += place(row + 1);
            columns.delete(c); up.delete(row + c); down.delete(row - c);
        }
        return ways;
    }
    return place(0);
}
for (let n = 1; n <= 8; n++) print(`${n} queens: ${queens(n)}`);
