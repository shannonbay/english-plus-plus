"""Twenty tasks. Each has a description, a reference solution, and inputs.

The first input is shown to the model as an example. The others are hidden.
Every task needs only whole numbers, text and lists, because English++ has
nothing for fractions yet. That favours English++, and the README says so.
"""

import math
from collections import Counter, deque


def ints(line):
    return [int(x) for x in line.split()]


def word_count(s):
    c = Counter(s.split())
    return "\n".join(f"{w} {n}" for w, n in sorted(c.items(), key=lambda p: (-p[1], p[0])))


def roman(s):
    table = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")]
    out = []
    for n in map(int, s.split()):
        r = ""
        for v, t in table:
            while n >= v:
                r += t
                n -= v
        out.append(r)
    return "\n".join(out)


def brackets(s):
    out = []
    for line in s.splitlines():
        stack = []
        ok = True
        for c in line:
            if c in "([{":
                stack.append(c)
            elif c in ")]}":
                if not stack or stack.pop() + c not in ("()", "[]", "{}"):
                    ok = False
                    break
        out.append("yes" if ok and not stack else "no")
    return "\n".join(out)


def run_length(s):
    out = []
    for line in s.splitlines():
        r = ""
        i = 0
        while i < len(line):
            j = i
            while j < len(line) and line[j] == line[i]:
                j += 1
            r += line[i] + str(j - i)
            i = j
        out.append(r)
    return "\n".join(out)


def caesar(s):
    lines = s.splitlines()
    k = int(lines[0])

    def shift(c):
        if "a" <= c <= "z":
            return chr((ord(c) - 97 + k) % 26 + 97)
        if "A" <= c <= "Z":
            return chr((ord(c) - 65 + k) % 26 + 65)
        return c

    return "\n".join("".join(map(shift, l)) for l in lines[1:])


def gcd_lcm(s):
    return "\n".join(f"{math.gcd(a, b)} {a * b // math.gcd(a, b)}" for a, b in map(ints, s.splitlines()))


def factors(s):
    out = []
    for n in map(int, s.split()):
        r, m, d = [], n, 2
        while d * d <= m:
            while m % d == 0:
                r.append(d)
                m //= d
            d += 1
        if m > 1:
            r.append(m)
        out.append(f"{n} = " + " x ".join(map(str, r)))
    return "\n".join(out)


def transpose(s):
    return "\n".join(" ".join(c) for c in zip(*[l.split() for l in s.splitlines()]))


def increasing(s):
    out = []
    for line in s.splitlines():
        a = ints(line)
        best = []
        for i, x in enumerate(a):
            best.append(1 + max([best[j] for j in range(i) if a[j] < x], default=0))
        out.append(max(best))
    return "\n".join(map(str, out))


def edit_distance(s):
    out = []
    for line in s.splitlines():
        a, b = line.split()
        row = list(range(len(b) + 1))
        for i, x in enumerate(a, 1):
            new = [i]
            for j, y in enumerate(b, 1):
                new.append(min(row[j] + 1, new[-1] + 1, row[j - 1] + (x != y)))
            row = new
        out.append(row[-1])
    return "\n".join(map(str, out))


def rpn(s):
    out = []
    for line in s.splitlines():
        st = []
        ok = True
        for t in line.split():
            if t in "+-*/":
                if len(st) < 2:
                    ok = False
                    break
                b, a = st.pop(), st.pop()
                if t == "/" and b == 0:
                    ok = False
                    break
                st.append(a + b if t == "+" else a - b if t == "-" else a * b if t == "*" else a // b)
            else:
                st.append(int(t))
        out.append(str(st[0]) if ok and len(st) == 1 else "error")
    return "\n".join(out)


def maze(s):
    g = s.splitlines()
    at = {c: (y, x) for y, r in enumerate(g) for x, c in enumerate(r) if c in "SE"}
    seen = {at["S"]: 0}
    q = deque([at["S"]])
    while q:
        y, x = q.popleft()
        if g[y][x] == "E":
            return str(seen[y, x])
        for p in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= p[0] < len(g) and 0 <= p[1] < len(g[0]) and g[p[0]][p[1]] != "#" and p not in seen:
                seen[p] = seen[y, x] + 1
                q.append(p)
    return "no path"


def bank(s):
    acc, out = {}, []
    for line in s.splitlines():
        w = line.split()
        if w[0] == "open":
            if w[1] in acc:
                out.append(f"{w[1]} already exists")
            else:
                acc[w[1]] = 0
        elif w[0] == "deposit":
            acc[w[1]] += int(w[2])
        elif acc[w[1]] < int(w[3]):
            out.append(f"{w[1]} has insufficient funds")
        else:
            acc[w[1]] -= int(w[3])
            acc[w[2]] += int(w[3])
    return "\n".join(out + [f"{n}: {b}" for n, b in acc.items()])


def life(s):
    lines = s.splitlines()
    g = lines[1:]
    for _ in range(int(lines[0])):
        def n(y, x):
            return sum(g[b][a] == "#" for b in range(max(0, y - 1), min(len(g), y + 2)) for a in range(max(0, x - 1), min(len(g[0]), x + 2)) if (b, a) != (y, x))
        g = ["".join("#" if n(y, x) == 3 or (n(y, x) == 2 and g[y][x] == "#") else "." for x in range(len(g[0]))) for y in range(len(g))]
    return "\n".join(g)


def anagrams(s):
    groups = {}
    for w in s.split():
        groups.setdefault("".join(sorted(w)), []).append(w)
    return "\n".join(" ".join(g) for g in groups.values())


def intervals(s):
    out = []
    for a, b in sorted(map(ints, s.splitlines())):
        if out and a <= out[-1][1]:
            out[-1][1] = max(out[-1][1], b)
        else:
            out.append([a, b])
    return "\n".join(f"{a} {b}" for a, b in out)


def bases(s):
    out = []
    for line in s.splitlines():
        text, a, b = line.split()
        n, r = int(text, int(a)), ""
        while n or not r:
            r = "0123456789abcdef"[n % int(b)] + r
            n //= int(b)
        out.append(r)
    return "\n".join(out)


def expressions(s):
    # The inputs hold only digits, spaces, parentheses and + - *.
    return "\n".join(str(eval(l, {"__builtins__": {}})) for l in s.splitlines())


def invoice(s):
    out, total = [], 0
    for line in s.splitlines():
        name, q, p = line.split(",")
        t = int(q) * int(p)
        total += t
        out.append(f"{name}: {t // 100}.{t % 100:02}")
    return "\n".join(out + [f"Total: {total // 100}.{total % 100:02}"])


def queens(s):
    def count(n, row=0, c=0, d=0, e=0):
        if row == n:
            return 1
        return sum(count(n, row + 1, c | 1 << x, d | 1 << (row + x), e | 1 << (row - x + n)) for x in range(n) if not (c >> x & 1 or d >> (row + x) & 1 or e >> (row - x + n) & 1))
    return "\n".join(str(count(int(x))) for x in s.split())


TASKS = {
    "word-count": (word_count, "The input is lower-case words separated by spaces and line breaks. For each different word print the word, a space and how often it occurs. Order by count, highest first, and then alphabetically.",
        ["the cat and the dog\nand the bird\n", "b a b a c\n", "one\n", "z z z y y x x w\nab abc ab b\n"]),
    "roman": (roman, "Each line of the input is a number from 1 to 3999. Print each as an upper-case Roman numeral on its own line.",
        ["4\n2024\n", "1\n9\n40\n90\n400\n900\n3999\n", "3888\n1444\n58\n"]),
    "brackets": (brackets, "For each line of the input print yes if its brackets ( ) [ ] { } are balanced and correctly nested, and no otherwise. Ignore all other characters. No line is empty.",
        ["(a[b]{c})\n(]\n", "((\n))\nabc\n([)]\n", "{[()()]}[]\n}{\nx(y)z)\n"]),
    "run-length": (run_length, "Each line of the input consists of lower-case letters. Print each line with every run of equal letters replaced by the letter and the length of the run.",
        ["aaabcc\nz\n", "abab\naaaaaaaaaaaa\n", "xxyyyx\nqqqqqqqqqqqqqqqqqqqqqqqqqqqqqr\n"]),
    "caesar": (caesar, "The first line of the input is a shift from -100 to 100. Print each of the remaining lines with every English letter moved forward in the alphabet by the shift, wrapping around and keeping its case. Leave other characters as they are.",
        ["3\nHello, xyz!\n", "-1\nabc ABC\nAardvark 42\n", "100\nThe quick brown fox.\n", "-79\nzZaA\n"]),
    "gcd-lcm": (gcd_lcm, "Each line of the input has two positive numbers below 1000000. For each line print their greatest common divisor, a space, and their least common multiple.",
        ["12 18\n7 5\n", "1 1\n100 10\n", "999999 999998\n270 192\n"]),
    "factors": (factors, "Each line of the input is a number from 2 to 1000000000. For each, print the number, ' = ', and its prime factors from smallest to largest joined by ' x '. Repeat repeated factors.",
        ["12\n7\n", "2\n1024\n999999937\n", "360\n1000000000\n994009\n"]),
    "transpose": (transpose, "The input is a matrix with one row per line and values separated by single spaces. Print its transpose in the same format.",
        ["1 2 3\n4 5 6\n", "7\n", "1\n2\n3\n", "-1 20\n300 4\n5 -66\n"]),
    "increasing": (increasing, "Each line of the input is a list of numbers separated by spaces. For each line print the length of the longest strictly increasing subsequence.",
        ["10 9 2 5 3 7 101 18\n1 1 1\n", "5\n5 4 3\n1 2 3 4\n", "-3 0 -2 1 -1 2 2 3\n0 8 4 12 2 10 6 14 1 9 5 13 3 11 7 15\n"]),
    "edit-distance": (edit_distance, "Each line of the input has two lower-case words. For each line print their Levenshtein distance: the fewest single-letter insertions, deletions and replacements that turn one into the other.",
        ["kitten sitting\nabc abc\n", "a b\nflaw lawn\n", "intention execution\na abcdef\nabcdef f\n"]),
    "rpn": (rpn, "Each line of the input is an expression in reverse Polish notation. Its tokens are separated by single spaces and are non-negative numbers or one of + - * /. Division drops the fraction, and never has a negative operand. For each line print the result, or error if an operator lacks operands, a division is by zero, or the end does not leave exactly one value.",
        ["3 4 + 2 *\n1 +\n", "5 1 2 + 4 * + 3 -\n1 0 /\n1 2\n", "7 2 /\n2 7 -\n+\n9\n100 10 / 5 / 3 *\n"]),
    "maze": (maze, "The input is a rectangular grid with S (start), E (end), # (wall) and . (open). Print the fewest steps from S to E, moving up, down, left or right through anything but walls, or no path if E cannot be reached.",
        ["S.#\n..E\n", "S#E\n", "SE\n", "S.......\n.######.\n.#E...#.\n.####.#.\n......#.\n.######.\n........\n", "S.#.\n.#.E\n#...\n"]),
    "bank": (bank, "Each line of the input is a command: 'open NAME', 'deposit NAME AMOUNT' or 'transfer FROM TO AMOUNT'. New accounts hold 0. If an opened account exists already, print 'NAME already exists' and change nothing. If a transfer exceeds the balance, print 'FROM has insufficient funds' and change nothing. Deposits and transfers name only existing accounts. After all commands print 'NAME: BALANCE' for each account in the order of opening.",
        ["open ann\nopen bob\ndeposit ann 50\ntransfer ann bob 20\ntransfer bob ann 30\n", "open x\nopen x\ndeposit x 5\nopen x\n", "open a\nopen b\nopen c\ndeposit b 10\ntransfer b a 10\ntransfer b c 1\ntransfer a c 4\ntransfer c c 4\n"]),
    "life": (life, "The first line of the input is a number of generations. The rest is a rectangular grid for Conway's Game of Life with # for live and . for dead cells. Cells outside the grid are always dead. Print the grid after that many generations.",
        ["1\n.....\n..#..\n..#..\n..#..\n.....\n", "0\n#.\n.#\n", "4\n.#....\n..#...\n###...\n......\n......\n......\n", "3\n####\n####\n####\n"]),
    "anagrams": (anagrams, "The input is lower-case words separated by spaces and line breaks. Group the words that are anagrams of each other. Print one group per line, its words separated by spaces. Keep the words in input order, and order groups by their first word's place in the input.",
        ["eat tea tan ate nat bat\n", "a\n", "abc cab\nabb bab aab\nabc\n"]),
    "intervals": (intervals, "Each line of the input is an interval: a start and an end separated by a space, with the start at most the end. Merge all intervals that overlap or share an endpoint, and print the results in the same format, ordered by start.",
        ["8 10\n1 3\n2 6\n", "1 4\n4 5\n6 7\n", "5 6\n-3 -1\n1 10\n2 3\n-1 0\n"]),
    "bases": (bases, "Each line of the input has a non-negative number written in lower case, the base it is written in, and a target base, separated by spaces. Bases run from 2 to 16. For each line print the number in the target base, in lower case and without leading zeros.",
        ["ff 16 2\n10 10 16\n", "0 2 7\n1010 2 10\n", "deadbeef 16 8\n666 7 13\n000f 16 10\n"]),
    "expressions": (expressions, "Each line of the input is an arithmetic expression with non-negative numbers, + - *, parentheses, and optional spaces. Multiplication comes before addition and subtraction, and operators otherwise group to the left. There are no signs in front of numbers or parentheses. For each line print the value.",
        ["1 + 2 * 3\n(1+2)*3\n", "10 - 3 - 2\n7\n2*(3+(4-1)*5)\n", "((8))\n5-2*4\n(1 + 2) * (3 - 10) - 100*2*3\n12 - (3 - (4 - 5))\n"]),
    "invoice": (invoice, "Each line of the input has an item name, a quantity and a unit price in cents, separated by commas. For each line print the name, ': ' and the line's cost in dollars with exactly two decimals. End with 'Total: ' and the overall cost in the same format.",
        ["coffee,2,450\npen,1,5\n", "big desk,1,100000\n", "a,3,33\nb,0,999\nc,10,10\nd e f,7,1501\n"]),
    "queens": (queens, "Each line of the input is a number N from 1 to 8. For each print the number of ways to place N queens on an N by N chessboard so that no two attack each other.",
        ["4\n1\n", "2\n6\n", "8\n5\n7\n3\n"]),
}
