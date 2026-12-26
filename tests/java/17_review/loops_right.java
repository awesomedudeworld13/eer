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
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n - k; i > k; i -= 1) { d[i - k] = d[i] * 0.5 + t; g[k + 1][i] = a[i]; SA[i] += a[i]; t ^= o.g[k][i]; } t += 7; }
    return t; }
  static int f1(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i < o.data.length - 1; i += 1) { if (--fuel < 0) return -77; a[i - k] = o.g[k][i]; if (g[k].length != b.length) { o.next = null; } if (g[k][i] < g[k][k + i]) break; a[i] ^= ((o.data[i - k] ^ b.length) ^ o.g[k][i - 1]); } t += 7; }
    return t; }
  static int f2(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i < n - 1; i += 1) { t += a[i - k]; if (i > 0 && o.data[i] != a[k + i]) { t = u.charAt(i - k); } else { a[i] = Math.max((o.g[k][k + i] + n), b[i]); } d[i] = d[i] * 0.5 + t; } t += 7; }
    return t; }
  static int f3(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i <= n; i += 3) { if (--fuel < 0) return -77; if (u.charAt(i) != u.charAt(k)) continue outer; i--; t ^= b[i]; d[i - 1] = d[k] * 0.5 + t; } t += 7; }
    return t; }
  static int f4(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = o.data.length - 1; i > 1; i -= 3) { if (--fuel < 0) return -77; o.g[k][i - k] = Math.max(a[i], s.charAt(i)); if ((a[i] & 3) == 0) { a[i - (2 - k)] = o.data[i]; } g[k][i] = u.charAt(k + i); if (i > 9) { if (i > 5) { t ^= half(a[i - k]); } else { o.data[i] += half(u.charAt(k + i)); } } else { i--; } } t += 7; }
    return t; }
  static int f5(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = a.length; i > -1; i -= 2) { if ((o.count & 3) == 0) { SA[k + i] ^= s.charAt(i); } else { g[0] = null; } t ^= a[i]; g[k][k] = b[i - 1]; a[i] = a[k]; } t += 7; }
    return t; }
  static int f6(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i < n - k; i += 3) { t = s.charAt(i); } t += 7; }
    return t; }
  static int f7(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n; i > k; i -= 1) { if (i > 8) continue outer; d[k] = d[i] * 0.5 + t; } t += 7; }
    return t; }
  static int f8(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i <= n; i += 3) { { int w2 = SA[k + i]; t += w2; } t += o.text.charAt(i); } t += 7; }
    return t; }
  static int f9(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i < n - 1; i += 3) { if (i > 0 && o.g[k][i] != o.data[i]) { g[k][i] = (SA[i] ^ SA[i - k]); } else { g[k][k] ^= u.charAt(k); } SN = 0; g[k + 1][i] = half(o.text.charAt(i)); } t += 7; }
    return t; }
  static int f10(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n; i > 0; i -= 1) { g[k][i - (2 - k)] ^= g[k][i]; } t += 7; }
    return t; }
  static int f11(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i < n - k; i += 3) { t += (i > 3 ? a[i - (2 - k)] : i); o.count = i; } t += 7; }
    return t; }
  static int f12(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i < s.length(); i += 2) { if ((s.charAt(i) & 3) == 0) { o.data[i] += o.text.charAt(i); } } t += 7; }
    return t; }
  static int f13(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = m; i >= 0; i -= 1) { t += Math.max(i, g[k + 1][i - 1]); t = (i > 0 && o.g[k][k + i] != o.g[k][i - (2 - k)] ? u.charAt(i) : i); d[i] = d[i] * 0.5 + t; } t += 7; }
    return t; }
  static int f14(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = o.data.length - 1; i >= -1; i -= 1) { if (--fuel < 0) return -77; SN = n; t ^= t; t ^= (s.charAt(i - 1) - half(s.charAt(i))); } t += 7; }
    return t; }
  static int f15(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i < n - k; i += 1) { if ((g[k][i] & 3) == 0) { g[k][i] = s.charAt(k + i); } else { a[i] += SA[k + i]; } o.g[k][i] += Math.max(a[i], half(g[k + 1][i])); } t += 7; }
    return t; }
  static int f16(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i < n; i += 1) { d[i] = d[i] * 0.5 + t; g[k + 1][i] ^= SA[i]; } t += 7; }
    return t; }
  static int f17(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = m; i >= -1; i -= 1) { if (--fuel < 0) return -77; { int w2 = o.g[k][i]; t += w2; } if (SA[i] > t) continue outer; SA[i] = (g[k + 1][i] * Math.max(o.g[k][k], o.g[k][i])); t ^= (b[i] + (a[i] ^ u.charAt(i - k))); } t += 7; }
    return t; }
  static int f18(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n - 5; i <= m; i += 2) { if (--fuel < 0) return -77; t ^= s.charAt(i); if (g[k][i] != a[k + i]) { t += o.g[k][i]; } o.data[i] = g[k + 1][i - k]; i++; } t += 7; }
    return t; }
  static int f19(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = k; i < m; i += 3) { g[k][i] = a[i]; o.lim = m; SA[i] += o.data[i]; if ((i & 3) == 0) return t; } t += 7; }
    return t; }
  static int f20(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i <= n - k; i += 2) { t ^= o.data[i]; if ((t & 3) == 0) { if ((g[k].length & 3) == 0) return t; } else { b[i - 1] ^= u.charAt(i - 1); } if ((o.text.charAt(i) & 3) == 0) { t ^= g[k][i]; } else { g[k][i - (2 - k)] = (a[i - k] + half(o.data[i])); } if ((g[k].length & 3) == 0) { g[k + 1][i] += SA[i - k]; } else { if (i > 6) { t += o.data[i]; } else { t += SA[i]; } } } t += 7; }
    return t; }
  static int f21(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = m; i >= 1; i -= 3) { if (i > 2) { o.count = t & 15; } } t += 7; }
    return t; }
  static int f22(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = s.length(); i > n - m; i -= 2) { d[i] = d[i] * 0.5 + t; t ^= k; if (i > 0 && i != t) { a[i - k] += SA[i - k]; } else { SA[i - (2 - k)] = SA[i - 1]; } a[i - (2 - k)] = s.charAt(i - k); } t += 7; }
    return t; }
  static int f23(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i < o.data.length - 1; i += 3) { if (--fuel < 0) return -77; SA[i - (2 - k)] += a[i]; if (a[i] < s.charAt(i)) continue outer; d[i - k] = d[i] * 0.5 + t; } t += 7; }
    return t; }
  static int f24(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = k; i <= m; i += 1) { t = o.data[i]; } t += 7; }
    return t; }
  static int f25(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n - k; i >= -1; i -= 3) { o.g[k][i - (2 - k)] += b[i]; } t += 7; }
    return t; }
  static int f26(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = -1; i < n - k; i += 1) { if ((m & 3) == 0) break; g[k][i] ^= g[k][i - 1]; } t += 7; }
    return t; }
  static int f27(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = s.length(); i > 0; i -= 3) { if (i > 0 && g[k].length != a[i - (2 - k)]) break; } t += 7; }
    return t; }
  static int f28(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 1; i <= o.data.length - 1; i += 3) { if (--fuel < 0) return -77; o.count = m; t = s.charAt(i); o.data[i - (2 - k)] = half((s.length() - o.data[i - k])); } t += 7; }
    return t; }
  static int f29(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = m; i >= n - m; i -= 1) { d[i - (2 - k)] = d[i] * 0.5 + t; } t += 7; }
    return t; }
  static int f30(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = m; i >= -1; i -= 3) { t += s.charAt(i - (2 - k)); if (i > 0 && a[i] != s.charAt(i)) { d[i] = d[i] * 0.5 + t; } b[i] = a[i - 1]; if ((b[i] & 3) == 0) { o.count = i; } else { o.data[i] ^= ((s.charAt(i) ^ u.charAt(i)) + (b[i] + a[i - k])); } } t += 7; }
    return t; }
  static int f31(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i < s.length(); i += 1) { if (a[i] == s.length()) { o.data[k + i] = a[i]; } else { t += g[k + 1][i]; } } t += 7; }
    return t; }
  static int f32(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n - 1; i > 0; i -= 2) { b[i] += o.data[i - k]; } t += 7; }
    return t; }
  static int f33(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n; i >= k; i -= 1) { if (--fuel < 0) return -77; o.data[i] = s.charAt(i); b[i] = half(b[i - k]); a[i] = ((b[k] ^ g[k].length) ^ g[k][i]); o.data[k + i] = (half(i) ^ (t * n)); } t += 7; }
    return t; }
  static int f34(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 0; i < o.data.length - 1; i += 2) { if (--fuel < 0) return -77; a[i] = i; d[i] = d[i] * 0.5 + t; } t += 7; }
    return t; }
  static int f35(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n - 1; i > 0; i -= 2) { o.data[i] ^= (a[i - k] ^ b.length); } t += 7; }
    return t; }
  static int f36(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = s.length(); i >= k; i -= 1) { g[k][i] = u.charAt(i); t = u.charAt(k + i); g[k][k + i] ^= o.data[i]; o.lim = t & 15; } t += 7; }
    return t; }
  static int f37(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = 2; i < n; i += 1) { o.data[i] += g[k].length; t ^= u.charAt(i - 1); } t += 7; }
    return t; }
  static int f38(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = a.length; i >= 1; i -= 1) { o.data[i] = o.data[i - 1]; if (i > 2) { SA[k] = s.length(); } else { t += a.length; } } t += 7; }
    return t; }
  static int f39(int[] a, int[] b, int[][] g, double[] d, String s, String u, O o, int n, int m, int k) {
    int t = 1, fuel = 900;
    outer: for (int q = 0; q < 2; q++) { k += q; for (int i = n; i >= 0; i -= 1) { a[i] ^= (g[k][i] - (b[i] - o.g[k][i - 1])); g[k + 1][k + i] ^= o.g[k][k]; a[i] ^= a[k]; t = half((s.length() + SA[i])); } t += 7; }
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
