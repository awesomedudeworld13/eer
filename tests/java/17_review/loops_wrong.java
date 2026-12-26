// Generated: loops over arrays and strings with all kinds of limits and indexes. Loops that check
// their indexes before they start must act like loops that check each one.
import java.util.*;
class O { int count, lim; int[] data; int[][] g; String text; O next;
  O(int c, int l, int[] d, int[][] g, String t, O n) { count = c; lim = l; data = d; this.g = g; text = t; next = n; } }
class Main {
  static int[] SA; static int SN; static final int H = 2;
  static int half(int x) { return x / H; }
  static int[] fill(int n, int s) { int[] r = new int[n]; for (int i = 0; i < n; i++) r[i] = (i * s + 5) % 23; return r; }
  static int f0(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i < n - k; i += 1) { t += o.g[k][i + o.lim]; t ^= (a[i * 2] ^ (g[k].length * SN)); } t += 7; }
    return t; }
  static int f1(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = o.g[1].length; i >= 0; i -= 3) { if (--fuel < 0) return -77; if (i > g.length) { g[k][i] += half(o.g[1].length); } t = g[k][(i + 2147483647) - 2147483647]; g[0] = null; a[(i + 2147483647) - 2147483647] = (SA[n - i] * o.next.data[i]); } t += 7; }
    return t; }
  static int f2(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i <= SN - k; i += 3) { if (--fuel < 0) return -77; if (i > 0 && g[k + 1][n - i] != o.text.charAt(i)) { if (i > 0 && o.lim != o.text.length()) return t; } else { o.next.data[0] ^= s.charAt(i + 1); } t += half((a.length + k)); a[i + o.lim] = (g[k][i] - b[i + 1]); } t += 7; }
    return t; }
  static int f3(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i < g[k].length - 1; i += 2) { t += g[k - 1][0]; t += g[k][i - (2 - k)]; d[a[i]] = d[i] * 0.5 + t; } t += 7; }
    return t; }
  static int f4(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 3; i > -1; i -= 3) { t += o.g[1].length; t = (g[SN][0] ^ g[k][i - 1]); d[i] = d[k] * 0.5 + t; b[k] += (g[k][i - 1] + s.charAt(i - k)); } t += 7; }
    return t; }
  static int f5(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i <= o.g[1].length; i += 1) { if (--fuel < 0) return -77; g[k - 1][i - k] ^= g[k - 1][k]; } t += 7; }
    return t; }
  static int f6(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i < a.length; i += 1) { o.text = u; if ((u.charAt(i + n - m) & 3) == 0) return t; } t += 7; }
    return t; }
  static int f7(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = SN + 1; i > -1; i -= 1) { if (--fuel < 0) return -77; o.next.data[i] += b[i * 2]; i++; SN = t & 7; g[SN][i * 2] = s.charAt(i); } t += 7; }
    return t; }
  static int f8(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 40; i >= n - m; i -= 2) { if (i < b[i]) break outer; } t += 7; }
    return t; }
  static int f9(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i < o.g[1].length; i += 1) { if (--fuel < 0) return -77; o.data[0] = g[k][0]; t ^= b[0]; d[i + o.lim] = d[i] * 0.5 + t; g[SN][(i + 2147483647) - 2147483647] += o.next.data[i - k]; } t += 7; }
    return t; }
  static int f10(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n - 5; i <= g[k].length; i += 3) { g[SN][0] = g[k][i]; g[k + 1][k] = o.next.data[i]; a[i + n - m] ^= o.next.data[i]; if ((SA.length & 3) == 0) { o.next.data[k] = half(a[0]); } } t += 7; }
    return t; }
  static int f11(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i < s.length(); i += 1) { o.data[k + i] = (g[k - 1][k + i] ^ Math.max(o.text.charAt(0), o.g[k][i])); o.lim = n; } t += 7; }
    return t; }
  static int f12(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i <= a.length + 1; i += 2) { g[k - 1][i + 1] = a[i + 1]; t = half(((g[SN][k + i] & 3) == 0 ? o.data[k] : i)); g[k][n - i] = ((s.charAt(i - (2 - k)) ^ g[k][a[i]]) - t); } t += 7; }
    return t; }
  static int f13(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = k; i < s.length(); i += 1) { if (--fuel < 0) return -77; t += Math.max((b[i - 1] + o.data[i * 2]), o.text.length()); } t += 7; }
    return t; }
  static int f14(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n - 5; i < s.length(); i += 1) { { int w2 = (g[k - 1][i] - u.charAt(i)); t += w2; } g[SN][i + n - m] += g[k][i - 1]; t ^= g[k][i + o.lim]; o.count = t & 15; } t += 7; }
    return t; }
  static int f15(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i <= 40; i += 1) { { int w2 = g[SN][i]; t += w2; } } t += 7; }
    return t; }
  static int f16(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = o.g[1].length + 1; i > k; i -= 1) { if (--fuel < 0) return -77; if (i > 5) break outer; if (i > 0 && o.text.charAt(0) != k) { d[i + n - m] = d[k] * 0.5 + t; } t = g[k - 1][k + i]; } t += 7; }
    return t; }
  static int f17(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i < o.lim; i += 1) { if (--fuel < 0) return -77; i--; g[k][(i + 2147483647) - 2147483647] = s.charAt(k + i); t = s.charAt(n - i); o.g[k][i] = s.charAt(i); } t += 7; }
    return t; }
  static int f18(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = b.length + 1; i >= 1; i -= 1) { b[i - (2 - k)] += u.charAt(i); o.next.data[k + i] += (o.next.data[i * 2] - o.text.charAt(0)); if (i > 5) { if ((g[k - 1][i + n - m] & 3) == 0) { t += t; } else { t += (u.charAt(i + o.lim) * (g[SN][i + 1] + o.data[(i + 2147483647) - 2147483647])); } } else { if (SN == u.charAt(i * 2)) break; } } t += 7; }
    return t; }
  static int f19(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n + 1; i > n - m; i -= 1) { o.count = n; o.next.data[i] ^= b[i + o.lim]; } t += 7; }
    return t; }
  static int f20(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = k; i <= o.count; i += 1) { if (--fuel < 0) return -77; d[i] = d[a[i]] * 0.5 + t; } t += 7; }
    return t; }
  static int f21(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = k; i <= 20; i += 1) { if (i > 0 && o.data.length != u.charAt(i - k)) { { int w1 = g[k][i]; t += w1; } } else { d[i - 1] = d[i] * 0.5 + t; } { int w2 = Math.max(Math.max(b[i - (2 - k)], o.text.charAt(i)), t); t += w2; } } t += 7; }
    return t; }
  static int f22(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = SA.length; i >= n - m; i -= 3) { o.next.data[k + i] = g[k + 1][i]; g[k - 1][i] += SA[k + i]; o.count = t & 15; o.data[i - (2 - k)] = g[k + 1][i - (2 - k)]; } t += 7; }
    return t; }
  static int f23(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i < m; i += 2) { if (--fuel < 0) return -77; g[k][i + 1]++; } t += 7; }
    return t; }
  static int f24(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i < o.data.length; i += 3) { if (--fuel < 0) return -77; o.next.data[0] ^= g[k + 1][k + i]; } t += 7; }
    return t; }
  static int f25(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i < g[k].length; i += 1) { if ((t & 3) == 0) return t; d[n - i] = d[i * 2] * 0.5 + t; g[SN][0] = g[k][i + n - m]; } t += 7; }
    return t; }
  static int f26(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = b.length; i >= 0; i -= 3) { if (i > 2) { t = o.data[(i + 2147483647) - 2147483647]; } o.lim = i; o.next.data[i * 2] ^= g[SN][i - (2 - k)]; } t += 7; }
    return t; }
  static int f27(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = o.g[1].length - 1; i >= -1; i -= 1) { if (--fuel < 0) return -77; if (i > 0 && u.charAt(i - (2 - k)) != g[SN][k]) { o.next.data[i + o.lim] = s.charAt(k + i); } d[i] = d[n - i] * 0.5 + t; t ^= i; } t += 7; }
    return t; }
  static int f28(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = SN; i > -1; i -= 1) { if (--fuel < 0) return -77; if (i > 0 && a.length != SA[k]) { o.next.data[k] ^= (o.g[k][i - k] ^ s.length()); } SA[i - k] = a[i]; o.g[k][i] ^= (a[i] ^ (o.lim ^ b[a[i]])); } t += 7; }
    return t; }
  static int f29(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i < o.text.length() + 1; i += 3) { if (--fuel < 0) return -77; if (i > 8) continue outer; } t += 7; }
    return t; }
  static int f30(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i < SN; i += 2) { if (--fuel < 0) return -77; i++; g[k + 1][k + i] = o.text.charAt(k); if (i > 2) break outer; } t += 7; }
    return t; }
  static int f31(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = SN - k; i >= 0; i -= 1) { if (--fuel < 0) return -77; SA[i + 1] ^= s.charAt(i - (2 - k)); SA[i - k] += (s.charAt(i - 1) - (o.next.data[i] - SN)); t = o.text.charAt(a[i]); a[k] = o.data[k + i]; } t += 7; }
    return t; }
  static int f32(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i < o.data.length; i += 1) { if (--fuel < 0) return -77; g[k][i - 1] = b[i]; o.data[k + i] = b[i - 1]; d[n - i] = d[i + n - m] * 0.5 + t; } t += 7; }
    return t; }
  static int f33(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -3; i >= k; i -= 1) { if (s.length() < o.g[1].length) { o.data[a[i]] += o.text.charAt(k + i); } SA[i * 2] = (o.next.data[n - i] + (SA[i - 1] + m)); } t += 7; }
    return t; }
  static int f34(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 9; i >= 1; i -= 3) { g[k - 1][i + o.lim] ^= g[SN][i - 1]; g[SN][i] = (s.length() < o.text.charAt(a[i]) ? Math.max(u.charAt(i - (2 - k)), a.length) : i); } t += 7; }
    return t; }
  static int f35(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = k; i <= o.g[1].length - 1; i += 1) { if (--fuel < 0) return -77; g[k + 1][i + 1] = ((i > 6 ? b[i - (2 - k)] : i) - u.charAt((i + 2147483647) - 2147483647)); b[i]++; } t += 7; }
    return t; }
  static int f36(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = o.count - 1; i >= 0; i -= 1) { if (--fuel < 0) return -77; g[k + 1][i + n - m] ^= (o.data[a[i]] ^ b[(i + 2147483647) - 2147483647]); } t += 7; }
    return t; }
  static int f37(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = o.count + 1; i > k; i -= 1) { if (--fuel < 0) return -77; d[i + o.lim] = d[i * 2] * 0.5 + t; } t += 7; }
    return t; }
  static int f38(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = g[k].length - k; i > 1; i -= 3) { o.count = i; d[i + n - m] = d[a[i]] * 0.5 + t; { int w2 = (o.data[i] - g[SN][i]); t += w2; } t ^= a[i - (2 - k)]; } t += 7; }
    return t; }
  static int f39(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = m; i >= 1; i -= 3) { a[i * 2] = u.charAt((i + 2147483647) - 2147483647); o.next.data[i + n - m] = g[k][i + o.lim]; g[k - 1][i + 1] = SA.length; if ((g.length & 3) == 0) continue; } t += 7; }
    return t; }
  static int run(int w, int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    return switch (w) {
      case 0 -> f0(a, b, g, d, s, u, o, n, m, k);
      case 1 -> f1(a, b, g, d, s, u, o, n, m, k);
      case 2 -> f2(a, b, g, d, s, u, o, n, m, k);
      case 3 -> f3(a, b, g, d, s, u, o, n, m, k);
      case 4 -> f4(a, b, g, d, s, u, o, n, m, k);
      case 5 -> f5(a, b, g, d, s, u, o, n, m, k);
      case 6 -> f6(a, b, g, d, s, u, o, n, m, k);
      case 7 -> f7(a, b, g, d, s, u, o, n, m, k);
      case 8 -> f8(a, b, g, d, s, u, o, n, m, k);
      case 9 -> f9(a, b, g, d, s, u, o, n, m, k);
      case 10 -> f10(a, b, g, d, s, u, o, n, m, k);
      case 11 -> f11(a, b, g, d, s, u, o, n, m, k);
      case 12 -> f12(a, b, g, d, s, u, o, n, m, k);
      case 13 -> f13(a, b, g, d, s, u, o, n, m, k);
      case 14 -> f14(a, b, g, d, s, u, o, n, m, k);
      case 15 -> f15(a, b, g, d, s, u, o, n, m, k);
      case 16 -> f16(a, b, g, d, s, u, o, n, m, k);
      case 17 -> f17(a, b, g, d, s, u, o, n, m, k);
      case 18 -> f18(a, b, g, d, s, u, o, n, m, k);
      case 19 -> f19(a, b, g, d, s, u, o, n, m, k);
      case 20 -> f20(a, b, g, d, s, u, o, n, m, k);
      case 21 -> f21(a, b, g, d, s, u, o, n, m, k);
      case 22 -> f22(a, b, g, d, s, u, o, n, m, k);
      case 23 -> f23(a, b, g, d, s, u, o, n, m, k);
      case 24 -> f24(a, b, g, d, s, u, o, n, m, k);
      case 25 -> f25(a, b, g, d, s, u, o, n, m, k);
      case 26 -> f26(a, b, g, d, s, u, o, n, m, k);
      case 27 -> f27(a, b, g, d, s, u, o, n, m, k);
      case 28 -> f28(a, b, g, d, s, u, o, n, m, k);
      case 29 -> f29(a, b, g, d, s, u, o, n, m, k);
      case 30 -> f30(a, b, g, d, s, u, o, n, m, k);
      case 31 -> f31(a, b, g, d, s, u, o, n, m, k);
      case 32 -> f32(a, b, g, d, s, u, o, n, m, k);
      case 33 -> f33(a, b, g, d, s, u, o, n, m, k);
      case 34 -> f34(a, b, g, d, s, u, o, n, m, k);
      case 35 -> f35(a, b, g, d, s, u, o, n, m, k);
      case 36 -> f36(a, b, g, d, s, u, o, n, m, k);
      case 37 -> f37(a, b, g, d, s, u, o, n, m, k);
      case 38 -> f38(a, b, g, d, s, u, o, n, m, k);
      case 39 -> f39(a, b, g, d, s, u, o, n, m, k);
      default -> 0; }; }
  public static void main(String[] x) {
    for (int w = 0; w < 40; w++) for (int v = 0; v < 7; v++) {
      int n = new int[]{20, 20, 33, 5, 0, 40, 20}[v], m = new int[]{20, 25, 30, 9, 3, 40, 12}[v];
      int[] a = fill(n, 3), b = fill(m, 7); SA = fill(n + 2, 5); SN = v % 3;
      int[][] g = {fill(n, 1), fill(n + 1, 2), v == 6 ? null : fill(m, 4), fill(40, 9)};
      double[] d = new double[n + 1];
      String s = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz".substring(0, n), u = v == 5 ? null : v == 2 ? "h\u00e9llo w\u00f6rld, this is long enough" : "xbcdxfghxjkl mnopq rstuvw";
      O p = new O(m, 1, b, g, s, null), o = new O(n, v == 3 ? -1 : 0, fill(n + 1, 11), g, v == 1 ? null : u, p);
      String r;
      try { r = "" + run(w, a, b, g, d, s, u, o, n, m, v & 1); }
      catch (RuntimeException e) { r = e.getClass().getSimpleName() + (e instanceof NullPointerException ? "" : " " + e.getMessage()); }
      long h = o.count * 31L + o.lim + SN * 7L;
      for (int[] y : new int[][]{a, b, SA, o.data, p.data, g[0], g[1], g[2], g[3]}) h = h * 1000003 + Arrays.hashCode(y);
      System.out.println(w + "." + v + " " + r + " " + h + " " + Arrays.hashCode(d));
    } } }
