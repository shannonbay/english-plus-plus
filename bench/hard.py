"""Sixteen harder tasks, in the same form as tasks.py.

Eight are longer programs. Four change an existing program, and four repair one
that has a single mistake. GIVEN holds those existing programs in both languages.

These tasks were written before any model tried them. Do not change the
language or the guide to suit them, or they stop being a fair test.
"""

import heapq


def store(s):
    data, undo, out = {}, [], []

    def put(key, value):
        if undo:
            undo[-1].append((key, data.get(key)))
        if value is None:
            data.pop(key, None)
        else:
            data[key] = value

    for line in s.splitlines():
        command, *rest = line.split()
        if command == "set":
            put(rest[0], int(rest[1]))
        elif command == "delete":
            put(rest[0], None)
        elif command == "get":
            out.append(str(data.get(rest[0], "none")))
        elif command == "count":
            out.append(str(list(data.values()).count(int(rest[0]))))
        elif command == "begin":
            undo.append([])
        elif not undo:
            out.append("no transaction")
        elif command == "commit":
            changes = undo.pop()
            if undo:
                undo[-1] += changes
        else:
            for key, value in reversed(undo.pop()):
                if value is None:
                    data.pop(key, None)
                else:
                    data[key] = value
    return "\n".join(out)


def workers(s):
    first, *lines = s.splitlines()
    waiting = {w[0]: (int(w[1]), w[2:]) for w in map(str.split, lines)}
    finish, running, now, out = {}, [], 0, []
    while waiting or running:
        for name in sorted(waiting):
            if len(running) < int(first) and all(finish.get(d, now + 1) <= now for d in waiting[name][1]):
                finish[name] = now + waiting.pop(name)[0]
                running.append(finish[name])
                out.append(f"{name} {now} {finish[name]}")
        now = min(running)
        running = [t for t in running if t > now]
    return "\n".join(out + [f"done {now}"])


def justify(s):
    first, *lines = s.splitlines()
    width, paragraphs = int(first), []
    for part in "\n".join(lines).split("\n\n"):
        rows, row = [], []
        for word in part.split():
            if row and len(" ".join(row + [word])) > width:
                rows.append(row)
                row = []
            row.append(word)
        out = []
        for r in rows:
            gaps = len(r) - 1
            if gaps:
                spare = width - sum(map(len, r))
                out.append("".join(w + " " * (spare // gaps + (i < spare % gaps)) for i, w in enumerate(r[:-1])) + r[-1])
            else:
                out.append(r[0])
        paragraphs.append("\n".join(out + [" ".join(row)]))
    return "\n\n".join(paragraphs)


def machine(s):
    code = [line.split() for line in s.splitlines()]
    labels = {c[1]: i for i, c in enumerate(code) if c[0] == "label"}
    registers, calls, at, out = {}, [], 0, []

    def value(x):
        return registers.get(x, 0) if x.isalpha() else int(x)

    while at < len(code):
        op, *a = code[at]
        at += 1
        if op == "load":
            registers[a[0]] = value(a[1])
        elif op == "add":
            registers[a[0]] = value(a[0]) + value(a[1])
        elif op == "sub":
            registers[a[0]] = value(a[0]) - value(a[1])
        elif op == "mul":
            registers[a[0]] = value(a[0]) * value(a[1])
        elif op == "print":
            out.append(str(value(a[0])))
        elif op == "jump" or op == "jzero" and value(a[0]) == 0 or op == "jneg" and value(a[0]) < 0:
            at = labels[a[-1]]
        elif op == "call":
            calls.append(at)
            at = labels[a[0]]
        elif op == "return":
            at = calls.pop()
        elif op == "halt":
            break
    return "\n".join(out)


def sheet(s):
    cells = {l.split()[0]: l.split()[2:] for l in s.splitlines()}
    known = {}

    def term(t, path):
        return cell(t, path) if t[0].isalpha() else int(t)

    def cell(name, path):
        if name in path or name not in cells:
            return None
        if name not in known:
            tokens = cells[name]
            values = [term(t, path | {name}) for t in tokens[::2]]
            if None in values:
                return None
            result = values[0]
            for op, v in zip(tokens[1::2], values[1:]):
                result = result + v if op == "+" else result - v if op == "-" else result * v
            known[name] = result
        return known[name]

    return "\n".join(f"{n} {'error' if (v := cell(n, frozenset())) is None else v}" for n in cells)


def roads(s):
    first, *lines = s.splitlines()
    start, end = first.split()
    near = {}
    for line in lines:
        a, b, km = line.split()
        near.setdefault(a, []).append((b, int(km)))
        near.setdefault(b, []).append((a, int(km)))
    queue, done = [(0, 1, [start])], set()
    while queue:
        km, count, path = heapq.heappop(queue)
        if path[-1] == end:
            return f"{km}\n{' '.join(path)}"
        if path[-1] not in done:
            done.add(path[-1])
            for town, more in near.get(path[-1], []):
                heapq.heappush(queue, (km + more, count + 1, path + [town]))
    return "no route"


def market(s):
    book, out = {"buy": [], "sell": []}, []
    for number, line in enumerate(s.splitlines()):
        side, quantity, price = line.split()
        quantity, price = int(quantity), int(price)
        sign = 1 if side == "sell" else -1
        other = book["buy" if side == "sell" else "sell"]
        while quantity and other and (other[0][2] - price) * sign >= 0:
            traded = min(quantity, other[0][3])
            out.append(f"trade {traded} {other[0][2]}")
            quantity -= traded
            other[0][3] -= traded
            if not other[0][3]:
                other.pop(0)
        if quantity:
            book[side].append([sign * price, number, price, quantity])
            book[side].sort()
    return "\n".join(out + [f"{side} {o[3]} {o[2]}" for side in ("sell", "buy") for o in book[side]])


def query(s):
    table, queries = s.split("\n\n")
    head, *rows = [line.split() for line in table.splitlines()]
    rows = [{h: int(v) if v.isdigit() else v for h, v in zip(head, r)} for r in rows]
    out = []
    for q in queries.splitlines():
        words = q.split()
        found = rows
        if "where" in words:
            column, op, value = words[words.index("where") + 1:][:3]
            value = int(value) if value.isdigit() else value
            found = [r for r in found if (r[column] == value if op == "=" else r[column] < value if op == "<" else r[column] > value)]
        if "order" in words:
            found = sorted(found, key=lambda r: r[words[words.index("order") + 1]], reverse=words[-1] == "desc")
        end = min([words.index(w) for w in ("where", "order") if w in words] + [len(words)])
        out += [" ".join(str(r[c]) for c in words[1:end]) for r in found] or ["nothing"]
        out.append("---")
    return "\n".join(out)


def library(s):
    copies, queues, out = {}, {}, []
    for line in s.splitlines():
        command, title, *rest = line.split()
        if command == "add":
            copies[title] = int(rest[0])
            queues[title] = []
        elif command == "queue":
            out.append(str(len(queues[title])))
        elif command == "borrow" and copies[title]:
            copies[title] -= 1
            out.append(f"{rest[0]} borrows {title}")
        elif command == "borrow":
            queues[title].append(rest[0])
            out.append(f"{rest[0]} waits for {title}")
        else:
            out.append(f"{rest[0]} returns {title}")
            if queues[title]:
                out.append(f"{queues[title].pop(0)} borrows {title}")
            else:
                copies[title] += 1
    return "\n".join(out)


def calculator(s):
    names, out = {}, []
    for line in s.splitlines():
        target, equals, rest = line.partition(" = ")
        words = [w if w in "+-*()" else str(names.get(w, 0)) if w.isalpha() else w for w in (rest if equals else line).split()]
        value = eval(" ".join(words))
        if equals:
            names[target] = value
        else:
            out.append(str(value))
    return "\n".join(out)


def rover(s):
    first, *lines = s.splitlines()
    width, height = map(int, first.split())
    walls = {tuple(map(int, l.split()[1:])) for l in lines[:-1]}
    x = y = dx = bumps = 0
    dy = 1
    for c in lines[-1]:
        if c == "L":
            dx, dy = -dy, dx
        elif c == "R":
            dx, dy = dy, -dx
        else:
            spot = ((x + dx) % width, (y + dy) % height)
            if spot in walls:
                bumps += 1
            else:
                x, y = spot
    return f"{x} {y} {bumps}"


def report(s):
    totals = {}
    for line in s.splitlines():
        region, product, amount = line.split()
        products = totals.setdefault(region, {})
        products[product] = products.get(product, 0) + int(amount)
    everything = sum(sum(p.values()) for p in totals.values())
    out = []
    for region, products in sorted(totals.items()):
        amount = sum(products.values())
        out.append(f"{region} {amount} {amount * 100 // everything}%")
        out += [f"  {p} {n}" for p, n in sorted(products.items(), key=lambda i: (-i[1], i[0]))]
    return "\n".join(out + [f"all {everything}"])


def rooms(s):
    booked, out = [], []
    for line in s.splitlines():
        room, start, end = line.split()
        start, end = int(start), int(end)
        free = all(room != r or end <= a or start >= b for r, a, b in booked)
        if free:
            booked.append((room, start, end))
        out.append("booked" if free else "taken")
    return "\n".join(out)


def ranking(s):
    players = sorted(((-int(l.split()[1]), l.split()[0]) for l in s.splitlines()))
    return "\n".join(f"{1 + sum(o < score for o, _ in players)} {name} {-score}" for score, name in players)


def history(s):
    items, saved, out = [], [], []
    for line in s.splitlines():
        command, *rest = line.split()
        if command == "add":
            items.append(rest[0])
        elif command == "save":
            saved = list(items)
        elif command == "restore":
            items = list(saved)
        else:
            out.append(" ".join(items) or "empty")
    return "\n".join(out)


def streak(s):
    out = []
    for line in s.splitlines():
        days = sorted(set(map(int, line.split())))
        best = max(sum(1 for _ in iter(lambda c=[d]: c.append(c[-1] + 1) or c[-2] in days, False)) for d in days)
        out.append(str(best))
    return "\n".join(out)


TASKS = {
    "store": (store, "Each line of the input is a command for a store of names and whole numbers. 'set a 5' gives a name a value. 'get a' prints its value, or none if it has none. 'delete a' removes its value, if any. 'count 5' prints how many names have that value. 'begin' opens a transaction, and transactions can be nested. 'rollback' closes the innermost open transaction and undoes everything that changed since it was opened. 'commit' closes the innermost open transaction and keeps its changes, which then belong to the transaction around it, if there is one. If no transaction is open, 'rollback' and 'commit' print no transaction.",
        ["set a 1\nbegin\nset a 2\nset b 2\ncount 2\nrollback\nget a\nget b\n", "begin\nset x 1\nbegin\nset x 2\nset y 2\ncommit\nget x\nrollback\nget x\nget y\ncommit\n", "set a 3\nbegin\ndelete a\nget a\ncount 3\nbegin\nset a 4\nrollback\nget a\ncommit\nget a\nrollback\n", "delete q\nset a 1\nset a 1\ncount 1\nset b 1\ncount 1\nbegin\ndelete b\nset b 9\ndelete b\nrollback\nget b\ncount 9\n"]),
    "workers": (workers, "The first line of the input is a number of workers. Each other line is a job: its name, its duration (at least 1), and the names of any jobs that must be finished before it starts. These can be listed on later lines, and there are no cycles. Time starts at 0. Whenever a worker is free and a job is ready, a worker starts it at once. If several jobs are ready, the alphabetically first starts first. A worker who finishes at some time can start another job at that same time, and jobs that depended on the finished one are ready then too. Print the name, start time and finish time of each job, in the order in which they start. Then print done and the time when everything is finished.",
        ["2\na 3\nb 2\nc 2 a\nd 1 b\n", "1\nz 1\ny 2 z\nx 3 z\n", "3\ne 1 c d\nd 2 a\nc 4 a\nb 6\na 1\nf 1\n", "2\na 2\nb 2\nc 5\nd 1 a b\ne 1 c\nab 2\n"]),
    "justify": (justify, "The first line of the input is a width. The rest is text with one or more words on each line. Single empty lines separate paragraphs. Print each paragraph again with as many words on each line as fit in the width with single spaces between them. Then widen the spaces so that each line is exactly as long as the width. If the spaces cannot be equal, the ones further left are one wider. The last line of a paragraph, and any line with a single word, keep single spaces and no space at the end. Print an empty line between paragraphs. No word is longer than the width.",
        ["16\nThis is an example of text\njustification.\n", "10\na b c d e f g h i j k\nlong\n\nabcdefghij kl\nmnopqrs tuv\n", "12\nthe quick brown fox jumps over the lazy dog\n\nend\n", "5\naa bb cc\ndd\n"]),
    "machine": (machine, "The input is a program for a small machine, with one instruction per line. Registers have names of lower-case letters and start at 0. In 'load r v', 'add r v', 'sub r v' and 'mul r v', r is a register that is set or changed, and v is a register or a whole number that may be negative. 'print r' prints a register. 'label x' marks a place and does nothing. 'jump x' continues at that label, 'jzero r x' does so only if r is 0, and 'jneg r x' only if r is negative. 'call x' continues at the label, and 'return' continues after the most recent call that has not returned yet. 'halt' ends the program, and so does reaching the end of it.",
        ["load n 3\nlabel top\nprint n\nsub n 1\njzero n end\njump top\nlabel end\nprint n\n", "load a 5\ncall square\nprint a\ncall square\nprint a\nhalt\nlabel square\nmul a a\nreturn\n", "load n 5\nload r 1\ncall fact\nprint r\nhalt\nlabel fact\njzero n out\nmul r n\nsub n 1\ncall fact\nadd deep 1\nprint deep\nlabel out\nreturn\n", "load x -3\nlabel up\njneg x more\nprint x\nhalt\nlabel more\nadd x 1\nprint x\njump up\n"]),
    "sheet": (sheet, "Each line of the input defines a cell of a spreadsheet, such as 'B2 = A1 + 3 * C1'. After the equals sign come whole numbers, which may be negative, and names of cells, with + - or * between them. Everything is separated by single spaces. Work out each formula from left to right, without any precedence, so 1 + 2 * 3 is 9. Cells may be used before the line that defines them. Print each cell in the order of the input, followed by a space and its value. Print error instead of the value if the cell uses a cell that is not defined, a cell whose own value is error, or itself, directly or through other cells.",
        ["A1 = 1 + 2 * 3\nB1 = C1 - A1\nC1 = 20\n", "A1 = B1\nB1 = C1 + 1\nC1 = A1\nD1 = 7 * -2\nE1 = A1 + D1\n", "X9 = X9\nY1 = Z1 + 1\nW1 = 4 - 10 * 2\nV1 = W1 * W1 - W1\n", "A1 = A2 + A2\nA2 = A3 + A3\nA3 = A4 + A4\nA4 = -1\nB1 = A1 * 0 + Q1\n"]),
    "roads": (roads, "The first line of the input has the names of two different towns. Each other line has the names of two towns and the length of the road between them, a positive whole number. Roads go both ways. Print the length of the shortest route from the first town to the second, and on the next line the towns on that route separated by spaces. If several routes are equally short, choose the one with the fewest towns, and among those the one whose first differing town comes first alphabetically. If there is no route, print no route.",
        ["a d\na b 1\nb d 5\na c 2\nc d 2\n", "a e\na b 2\nb e 2\na c 1\nc d 1\nd e 2\n", "x y\nx z 4\n", "s t\ns b 3\ns a 3\na t 3\nb t 3\ns c 1\nc a 1\nc b 2\n", "p q\np r 10\nr q 10\np q 21\np u 1\nu v 1\nv r 1\n"]),
    "market": (market, "Each line of the input is an order such as 'buy 10 50' or 'sell 5 48': the quantity and the price limit. Orders are handled one at a time. A new order trades at once with waiting orders of the other kind, as long as it has quantity left and the prices allow it: a buyer pays at most their limit, and a seller accepts no less than theirs. It takes the best price for itself first, and among equal prices the order that has waited longest. Each trade happens at the price of the waiting order. For each trade print trade, the quantity and the price. Quantity that is left over waits. At the end print the waiting orders with their remaining quantity in the same form as the input: first the sell orders from lowest to highest price, and then the buy orders from highest to lowest price. Equal prices are in the order in which they arrived.",
        ["sell 5 50\nsell 5 48\nbuy 7 50\nbuy 4 40\n", "buy 3 10\nbuy 3 10\nbuy 2 12\nsell 6 10\nsell 9 11\n", "sell 1 5\nbuy 1 4\nsell 2 4\nbuy 10 100\nsell 3 100\n", "buy 5 7\nsell 5 7\n", "sell 4 9\nsell 4 9\nbuy 6 9\nsell 1 8\nbuy 1 1\nbuy 2 2\nbuy 3 1\n"]),
    "query": (query, "The input starts with a table: a line with the names of its columns, and then one line per row, with values separated by single spaces. A column has either only non-negative whole numbers or only words. After an empty line come queries, one per line, such as 'select name age where age > 30 order name desc'. After select come the columns to print. 'where' and 'order' are optional but always in this order. The condition has a column, one of = < >, and a value. Columns of words are only used with =. Order sorts by number or alphabetically, from low to high, or from high to low if desc follows. Rows that tie keep the order of the table. For each query print the chosen values of each matching row separated by spaces, or the word nothing if no row matches, and then a line with ---.",
        ["name age\nann 41\nbob 9\ncyd 100\n\nselect name where age > 9 order age desc\nselect age\n", "a b c\nx 1 q\ny 1 r\nz 0 q\n\nselect c a order b\nselect a where c = q order b desc\nselect a where b < 0\n", "city size\noslo 7\nrome 28\nbern 1\nlima 100\n\nselect size size city order city\nselect city where size < 28 order size desc\nselect city where city = rome\n", "k v\na 2\nb 10\nc 2\nd 10\n\nselect k v order v\nselect k order v desc\n"]),
    "change-library": (library, "This program lends books. Change it so that people can wait for a book. If someone wants to borrow a book and no copy is there, print for example bob waits for dune instead of the present message, and put them at the end of the queue for that book. When a book is returned and someone is waiting for it, the person who has waited longest borrows it at once, so after the line about the return print for example bob borrows dune. The new command 'queue dune' prints how many people are waiting for that book.",
        ["add dune 1\nborrow dune ann\nborrow dune bob\nqueue dune\nreturn dune ann\nqueue dune\n", "add x 2\nadd y 1\nborrow x a\nborrow x b\nborrow x c\nborrow y c\nborrow x d\nqueue x\nqueue y\nreturn x b\nreturn x a\nreturn x c\nborrow x e\n", "add z 0\nborrow z a\nreturn z q\nreturn z a\nborrow z b\n"]),
    "change-calculator": (calculator, "This program prints the value of each line, where everything is separated by single spaces. Change it so that expressions can also contain parentheses, which can be nested, and names made of lower-case letters. A line such as 'total = 2 * ( n + 1 )' gives a name a value, replacing any earlier one, and prints nothing. A name that has no value yet counts as 0.",
        ["1 + 2 * 3\nn = 4\n( 1 + n ) * 2\n", "x\nx = x + 5\nx = x * x\nx - ( 3 - ( 2 - 1 ) )\n", "( ( 7 ) )\n10 - 2 - 3\na = 2\nb = a * ( a + 1 ) * a\nb - a * 2\n( b - a ) * ( a - b )\n"]),
    "change-rover": (rover, "This program follows the commands L (turn left), R (turn right) and F (move forward) and prints where the rover ends. It starts at 0 0 and faces north, where y grows. Change it as follows. The first line of the input is now the width and height of the world. Then come any number of lines such as 'wall 2 3', which say that there is a wall at x 2 and y 3. The last line has the commands. A rover that leaves the world on one side comes back in on the opposite side. If the rover would move into a wall, it stays where it is and that counts as a bump. Print x, y and the number of bumps, separated by spaces.",
        ["5 5\nwall 0 2\nFFRFLF\n", "3 4\nLFFFF\n", "4 3\nwall 3 0\nwall 0 2\nLFRRRFFRFFF\n", "1 2\nwall 0 1\nFRFLF\n"]),
    "change-report": (report, "This program reads lines with a region, a product and an amount, and prints the total of each region in alphabetical order. The same region and product can occur several times. Change it as follows. After the total of a region print a space and its share of the total of all regions in percent, rounded down, with a % sign. Below each region print its products with their totals, each on its own line after two spaces, from the highest total to the lowest and alphabetically if they tie. As the last line print all and the total of all regions.",
        ["north tea 5\nsouth tea 3\nnorth jam 2\n", "b x 1\na z 4\na y 4\nb w 10\na x 9\nb x 9\n", "one only 7\n", "c p 1\nc q 2\nc p 1\nd q 1\nc r 3\n"]),
    "fix-rooms": (rooms, "This program reads bookings: a room, the hour when it starts and the hour when it ends. It should print booked if the room is free for the whole time, and otherwise taken. Only accepted bookings make a room busy, and one booking may start in the hour when another ends. The program has one mistake. Find and repair it.",
        ["red 9 11\nred 10 12\nred 11 12\nblue 9 11\n", "a 5 7\na 4 8\na 7 9\na 1 5\na 0 2\n", "a 1 10\na 3 4\nb 3 4\nb 1 10\nb 4 5\n"]),
    "fix-ranking": (ranking, "This program reads lines with a name and a score, and should print the place, name and score of each player, from the highest score to the lowest and alphabetically if they tie. Players who tie share a place, and the places they take up are skipped, as in sport: after two players in place 1 comes place 3. The program has one mistake. Find and repair it.",
        ["ann 5\nbob 9\ncyd 7\n", "d 1\nc 3\nb 3\na 2\n", "x 5\nw 5\nv 5\nu 4\nt 4\ns 0\n"]),
    "fix-history": (history, "This program keeps a list of words. 'add x' adds a word at the end, 'show' prints the words or empty if there are none, 'save' remembers the present list, and 'restore' brings back the list as it was at the last save. The same save can be restored several times, and before the first save restoring gives an empty list. The program has one mistake. Find and repair it.",
        ["add a\nsave\nshow\nadd b\nshow\n", "add a\nsave\nadd b\nrestore\nshow\nadd c\nshow\nrestore\nshow\n", "restore\nadd q\nshow\nrestore\nshow\nadd r\nsave\nadd s\nsave\nadd t\nrestore\nadd u\nrestore\nshow\n"]),
    "fix-streak": (streak, "Each line of the input has the numbers of the days on which someone exercised, in any order and possibly with repeats. For each line the program should print the largest number of days in a row. The program has one mistake. Find and repair it.",
        ["1 2 3 7 8\n5\n", "9 1 8 2 7 6\n", "4 4 5 5 9\n10 12 14\n3 2 1 1\n"]),
}

GIVEN = {
    "change-library": {"epp": """The copies is a new Map of Text to Number.

The program lends a Text called title to a Text called person:
    If the value of title in copies is 0:
        The program prints "no copies of " followed by title.
        The work ends.
    The value of title in copies shrinks by 1.
    The program prints person followed by " borrows " followed by title.

The program accepts a Text called title from a Text called person:
    The program prints person followed by " returns " followed by title.
    The value of title in copies grows by 1.

The program runs:
    For each line in the lines of the input of the program:
        words is the pieces of line by " ".
        command is the item of words at 1.
        title is the item of words at 2.
        If command is "add":
            The value of title in copies becomes the number of the item of words at 3.
        Otherwise, if command is "borrow":
            The program lends title to the item of words at 3.
        Otherwise:
            The program accepts title from the item of words at 3.
""", "python": """import sys

copies = {}


def lend(title, person):
    if copies[title] == 0:
        print("no copies of", title)
        return
    copies[title] -= 1
    print(person, "borrows", title)


def accept(title, person):
    print(person, "returns", title)
    copies[title] += 1


for line in sys.stdin.read().splitlines():
    words = line.split(" ")
    command, title = words[0], words[1]
    if command == "add":
        copies[title] = int(words[2])
    elif command == "borrow":
        lend(title, words[2])
    else:
        accept(title, words[2])
"""},
    "change-calculator": {"epp": """A Reader has a List of Text called words and a Number called spot.

A Reader called reader is finished:
    The answer is the spot of reader is greater than the length of the words of reader.

A Reader called reader is accepting a Text called word:
    If reader is finished:
        The answer is false.
    If the item of the words of reader at the spot of reader is not word:
        The answer is false.
    The spot of reader grows by 1.
    The answer is true.

The factor of a Reader called reader is a Number:
    word is the item of the words of reader at the spot of reader.
    The spot of reader grows by 1.
    The answer is the number of word.

The product of a Reader called reader is a Number:
    result is the factor of reader.
    While reader is accepting "*":
        result becomes result times the factor of reader.
    The answer is result.

The sum of a Reader called reader is a Number:
    result is the product of reader.
    While true:
        If reader is accepting "+":
            result grows by the product of reader.
        Otherwise, if reader is accepting "-":
            result shrinks by the product of reader.
        Otherwise:
            The answer is result.
    The answer is result.

The program runs:
    For each line in the lines of the input of the program:
        reader is a new Reader with words the pieces of line by " " and spot 1.
        The program prints the sum of reader.
""", "python": """import sys


class Reader:
    def __init__(self, words):
        self.words = words
        self.spot = 0

    def finished(self):
        return self.spot >= len(self.words)

    def accept(self, word):
        if self.finished() or self.words[self.spot] != word:
            return False
        self.spot += 1
        return True

    def factor(self):
        word = self.words[self.spot]
        self.spot += 1
        return int(word)

    def product(self):
        result = self.factor()
        while self.accept("*"):
            result *= self.factor()
        return result

    def sum(self):
        result = self.product()
        while True:
            if self.accept("+"):
                result += self.product()
            elif self.accept("-"):
                result -= self.product()
            else:
                return result


for line in sys.stdin.read().splitlines():
    print(Reader(line.split(" ")).sum())
"""},
    "change-rover": {"epp": """A Rover has a Number called x, a Number called y, a Number called x-step and a Number called y-step.

A Rover called rover turns left:
    old is the x-step of rover.
    The x-step of rover becomes 0 minus the y-step of rover.
    The y-step of rover becomes old.

A Rover called rover advances:
    The x of rover grows by the x-step of rover.
    The y of rover grows by the y-step of rover.

A Rover called rover obeys a Text called commands:
    For each i from 1 to the length of commands:
        command is the slice of commands from i to i.
        If command is "F":
            rover advances.
        Otherwise, if command is "L":
            rover turns left.
        Otherwise:
            For each turn from 1 to 3:
                rover turns left.

The program runs:
    rover is a new Rover with x 0, y 0, x-step 0, y-step 1.
    rover obeys the line of the program.
    The program prints the x of rover followed by " " followed by the y of rover.
""", "python": """class Rover:
    def __init__(self):
        self.x = 0
        self.y = 0
        self.x_step = 0
        self.y_step = 1

    def turn_left(self):
        self.x_step, self.y_step = -self.y_step, self.x_step

    def advance(self):
        self.x += self.x_step
        self.y += self.y_step

    def obey(self, commands):
        for command in commands:
            if command == "F":
                self.advance()
            elif command == "L":
                self.turn_left()
            else:
                for _ in range(3):
                    self.turn_left()


rover = Rover()
rover.obey(input())
print(rover.x, rover.y)
"""},
    "change-report": {"epp": """The program runs:
    totals is a new Map of Text to Number.
    For each line in the lines of the input of the program:
        words is the pieces of line by " ".
        region is the item of words at 1.
        totals starts region at 0.
        The value of region in totals grows by the number of the item of words at 3.
    regions is the keys of totals.
    The program sorts regions.
    For each region in regions:
        The program prints region followed by " " followed by the value of region in totals.
""", "python": """import sys

totals = {}
for line in sys.stdin.read().splitlines():
    region, product, amount = line.split(" ")
    totals.setdefault(region, 0)
    totals[region] += int(amount)
for region in sorted(totals):
    print(region, totals[region])
"""},
    "fix-rooms": {"epp": """A Booking has a Text called room, a Number called start and a Number called finish.

A Booking called booking is blocking a Booking called other:
    If the room of booking is not the room of other:
        The answer is false.
    If the start of other is at least the start of booking and the start of other is less than the finish of booking:
        The answer is true.
    The answer is the finish of other is greater than the start of booking and the finish of other is at most the finish of booking.

The program runs:
    bookings is a new List of Booking.
    For each line in the lines of the input of the program:
        words is the pieces of line by " ".
        wish is a new Booking with room the item of words at 1, start the number of the item of words at 2, finish the number of the item of words at 3.
        free is true.
        For each booking in bookings:
            If booking is blocking wish:
                free becomes false.
        If free:
            bookings gains wish.
            The program prints "booked".
        Otherwise:
            The program prints "taken".
""", "python": """import sys


class Booking:
    def __init__(self, room, start, finish):
        self.room = room
        self.start = start
        self.finish = finish

    def is_blocking(self, other):
        if self.room != other.room:
            return False
        if other.start >= self.start and other.start < self.finish:
            return True
        return other.finish > self.start and other.finish <= self.finish


bookings = []
for line in sys.stdin.read().splitlines():
    words = line.split(" ")
    wish = Booking(words[0], int(words[1]), int(words[2]))
    free = True
    for booking in bookings:
        if booking.is_blocking(wish):
            free = False
    if free:
        bookings.append(wish)
        print("booked")
    else:
        print("taken")
"""},
    "fix-ranking": {"epp": """A Player has a Text called name and a Number called score.

The program runs:
    players is a new List of Player.
    For each line in the lines of the input of the program:
        words is the pieces of line by " ".
        players gains a new Player with name the item of words at 1, score the number of the item of words at 2.
    The program sorts players by name.
    The program sorts players by falling score.
    place is 0.
    last is -1.
    For each player in players:
        If the score of player is not last:
            place grows by 1.
            last becomes the score of player.
        The program prints place followed by " " followed by the name of player followed by " " followed by the score of player.
""", "python": """import sys


class Player:
    def __init__(self, name, score):
        self.name = name
        self.score = score


players = []
for line in sys.stdin.read().splitlines():
    words = line.split(" ")
    players.append(Player(words[0], int(words[1])))
players.sort(key=lambda player: player.name)
players.sort(key=lambda player: player.score, reverse=True)
place = 0
last = -1
for player in players:
    if player.score != last:
        place += 1
        last = player.score
    print(place, player.name, player.score)
"""},
    "fix-history": {"epp": """The copy of a List of Text called words is a List of Text:
    result is a new List of Text.
    For each word in words:
        result gains word.
    The answer is result.

The program runs:
    words is a new List of Text.
    saved is a new List of Text.
    For each line in the lines of the input of the program:
        parts is the pieces of line by " ".
        command is the item of parts at 1.
        If command is "add":
            words gains the item of parts at 2.
        Otherwise, if command is "save":
            saved becomes the copy of words.
        Otherwise, if command is "restore":
            words becomes saved.
        Otherwise, if words is empty:
            The program prints "empty".
        Otherwise:
            The program prints the joining of words with " ".
""", "python": """import sys


def copy(words):
    result = []
    for word in words:
        result.append(word)
    return result


words = []
saved = []
for line in sys.stdin.read().splitlines():
    parts = line.split(" ")
    command = parts[0]
    if command == "add":
        words.append(parts[1])
    elif command == "save":
        saved = copy(words)
    elif command == "restore":
        words = saved
    elif not words:
        print("empty")
    else:
        print(" ".join(words))
"""},
    "fix-streak": {"epp": """The streak of a List of Number called days is a Number:
    best is 0.
    length is 0.
    last is -1.
    For each day in days:
        If day is last plus 1 and length is greater than 0:
            length grows by 1.
        Otherwise, if day is not last:
            best becomes the maximum of best and length.
            length becomes 1.
        last becomes day.
    The answer is best.

The program runs:
    For each line in the lines of the input of the program:
        days is the number of each word in the pieces of line by " ".
        The program sorts days.
        The program prints the streak of days.
""", "python": """import sys


def streak(days):
    best = 0
    length = 0
    last = -1
    for day in days:
        if day == last + 1 and length > 0:
            length += 1
        elif day != last:
            best = max(best, length)
            length = 1
        last = day
    return best


for line in sys.stdin.read().splitlines():
    days = [int(word) for word in line.split(" ")]
    days.sort()
    print(streak(days))
"""},
}
