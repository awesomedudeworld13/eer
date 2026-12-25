// style: class
// `a op= b` means `a = (type of a) (a op b)`, with a evaluated once.
public class CompoundAssignment {
    static int calls = 0;

    static int index() {
        calls++;
        return 1;
    }

    static int[] array(int[] a) {
        calls += 100;
        return a;
    }

    int field = 10;
    static long total = 5;

    public static void main(String[] args) {
        byte b = 10;
        b += 1;
        System.out.println("byte 10 += 1: " + b);
        b += 120;
        System.out.println("byte += 120: " + b);
        b *= 2;
        System.out.println("byte *= 2: " + b);
        b -= 200;
        System.out.println("byte -= 200: " + b);
        b /= 3;
        System.out.println("byte /= 3: " + b);
        b %= 7;
        System.out.println("byte %= 7: " + b);
        b = 100;
        b *= 1.5;
        System.out.println("byte 100 *= 1.5: " + b);
        b = 100;
        b += 1e10;
        System.out.println("byte 100 += 1e10: " + b);
        b = 5;
        b ^= 0xFF;
        System.out.println("byte 5 ^= 0xFF: " + b);
        b |= 0x100;
        System.out.println("byte |= 0x100: " + b);
        b &= 0x0F;
        System.out.println("byte &= 0x0F: " + b);

        short s = 1000;
        s *= 100;
        System.out.println("short 1000 *= 100: " + s);
        s += 0.9;
        System.out.println("short += 0.9: " + s);
        s <<= 3;
        System.out.println("short <<= 3: " + s);

        char c = 'a';
        c += 1;
        System.out.println("char 'a' += 1: " + c);
        c += 1.7;
        System.out.println("char += 1.7: " + c);
        c -= 'b' - 'a';
        System.out.println("char -= 1: " + c);

        int i = 5;
        i *= 2.7;
        System.out.println("int 5 *= 2.7: " + i);
        i += 3.5;
        System.out.println("int += 3.5: " + i);
        i -= 0.1;
        System.out.println("int -= 0.1: " + i);
        i /= 0.3;
        System.out.println("int /= 0.3: " + i);
        i -= 2 - 1;
        System.out.println("int -= 2 - 1: " + i);
        i *= 2 + 3;
        System.out.println("int *= 2 + 3: " + i);
        i += 10000000000L;
        System.out.println("int += 10000000000L: " + i);
        i = 7;
        i += 1e20;
        System.out.println("int 7 += 1e20: " + i);
        i = 7;
        i %= 4;
        System.out.println("int 7 %= 4: " + i);
        i = 1 << 30;
        i += i;
        System.out.println("int += itself: " + i);
        i = 'a';
        i += 'b';
        System.out.println("int 'a' += 'b': " + i);

        long l = Long.MAX_VALUE;
        l += 1;
        System.out.println("long max += 1: " + l);
        l = 10;
        l *= 0.25;
        System.out.println("long 10 *= 0.25: " + l);
        l = Long.MAX_VALUE;
        l -= 0.0;
        System.out.println("long max -= 0.0: " + l);
        l = 123456789123456789L;
        l += 0f;
        System.out.println("long += 0f: " + l);

        float f = 1;
        f /= 3;
        System.out.println("float 1 /= 3: " + f);
        f += 0.1;
        System.out.println("float += 0.1: " + f);
        double d = 10;
        d /= 4;
        d -= 1;
        d *= -2;
        d %= 2;
        System.out.println("double: " + d);

        boolean flag = true;
        flag &= false;
        System.out.println("true &= false: " + flag);
        flag |= true;
        System.out.println("false |= true: " + flag);
        flag ^= true;
        System.out.println("true ^= true: " + flag);

        String text = "a";
        text += 1 + 2;
        text += 'c';
        text += 1.0;
        text += true;
        text += null;
        System.out.println("String: " + text);

        int[] a = {1, 2, 3};
        a[index()] += 10;
        a[index()]++;
        --a[index()];
        a[index()] <<= 2;
        System.out.println("array " + a[0] + " " + a[1] + " " + a[2] + ", calls " + calls);
        array(a)[index()] -= 8;
        System.out.println("array " + a[1] + ", calls " + calls);
        byte[] bytes = {127, -128};
        bytes[0]++;
        bytes[1] -= 1;
        System.out.println("bytes " + bytes[0] + " " + bytes[1]);

        CompoundAssignment object = new CompoundAssignment();
        object.field += 5;
        object.field *= object.field;
        object.field--;
        total <<= 40;
        total |= 1;
        System.out.println("field " + object.field + ", static " + total);

        // The value of an assignment is the value that was stored.
        int stored = (b += 300);
        System.out.println("b += 300 gives " + stored);
        int x, y, z;
        x = y = z = 4;
        x += y -= z *= 2;
        System.out.println("chain " + x + " " + y + " " + z);

        // The left operand is read before the right one is evaluated.
        int k = 5;
        k += k++ * 2 + k;
        System.out.println("k += k++ * 2 + k: " + k);
        k = 3;
        k -= k -= 1;
        System.out.println("k -= k -= 1: " + k);
        int p = 12;
        int q = 25;
        p ^= q ^= p ^= q;
        System.out.println("xor swap in one line: " + p + " " + q);
    }
}
