# English++ language guide

This page is the whole language. To have an LLM write English++, put this page in its context.

## A complete program

```
Note: Totals the amounts in a file with lines such as "coffee,450".

An Expense has a Text called label and a Number called cents.

The limit is 1000.

The program runs:
    expenses is a new List of Expense.
    For each line in the lines of the contents of "expenses.txt":
        parts is the pieces of line by ",".
        expenses gains a new Expense with label the item of parts at 1, cents the number of the item of parts at 2.
    For each expense in expenses:
        If expense is larger than limit:
            The program prints the label of expense followed by " is over the limit".
    The program prints "Total: " followed by the total of the cents of each expense in expenses.

An Expense called expense is larger than a Number called amount:
    The answer is the cents of expense is greater than amount.
```

## Rules of form

- A sentence is **subject, verb, object**, and ends with a period. It may continue over several lines.
- A line that ends with a colon owns the block below it, indented by four spaces.
- Declarations start at the left margin, in any order. `The program runs:` is where the program begins.
- Types begin with a capital letter: `Number`, `Text`, `Truth`, `List of Number`, `Map of Text to Number`, `Expense`. Other names are lower case and may contain hyphens. The first word of a sentence may be capitalized anyway.
- `the` before a plain name is optional: `total` and `the total` are the same.
- `Note:` at the start of a sentence makes the rest of the line a comment.
- There are no operator symbols.
- These words cannot be names: `an the is becomes and or not if otherwise while for of new true false program answer work loop that`, and the prepositions listed below.

## Declarations

| To define | Write |
|---|---|
| A thing | `A Point has a Number called x and a Number called y.` |
| A verb (acts, no answer) | `An Account called payee receives a Number called amount from an Account called payer:` |
| A verb of the program | `The program greets a Text called name:` |
| A noun (answers with a value) | `The distance of a Point called start to a Point called finish is a Number:` |
| An adjective (answers with a Truth) | `A Number called n is prime:`, `A Text called word is an operator:` or `A Shape called shape is wider than a Shape called other:` |
| A global value | `The limit is 10.` |
| Another file | `The program uses "shapes.epp".` |

- Verbs end in `s`. The words that carry extra values are: `to from in into with at by on onto for as under over than`, and between two values also `and`: `A Number called n is between a Number called low and a Number called high:`.
- A definition has one subject. The other values follow a preposition: `A Number called row is free with a Number called column:`.
- Verbs, nouns and adjectives may have several words: `The roman numeral of a Number called n is a Text:`, `A Scanner called scanner skips spaces:`. Do not use articles or prepositions inside such a name.
- The name of a value, a part or a global is always one word. Join words with a hyphen: `unit-price`.
- One word can have several definitions with different types or prepositions. The types must match exactly.
- Your own definition is used instead of a built-in one for the same types.
- A global value cannot depend on your own nouns or adjectives.

## Sentences

```
total is 0.                                  Note: introduces a name
total becomes total times 2.                 Note: changes it
total grows by 1.                            Note: adds to a Number
The value of name in ages shrinks by 5.      Note: subtracts, here from a value in a map
The x of point becomes 5.
The item of numbers at 1 becomes 9.
payee receives 10 from payer.                Note: uses a verb
numbers gains 5.                             Note: adds to the end of a list
numbers shrinks to 2.                        Note: keeps the first 2 items
The value of name in ages becomes 30.        Note: adds to a map, or changes it
counts starts word at 0.                     Note: adds to a map only if the key is new
ages loses name.                             Note: removes a key from a map, if it is there
The program sorts numbers.                   Note: lowest first
The program sorts players by score.          Note: by a part or a noun of each item
The program sorts players by falling score.  Note: highest first
The answer is total.                         Note: answers and leaves a noun or adjective
The work ends.                               Note: leaves a verb early
The loop ends.
The loop continues.
```

```
If total is greater than 10:
    ...
Otherwise, if total is 0:
    ...
Otherwise:
    ...
While total is less than 10:
    ...
For each name in names:
    ...
For each name in ages:                       Note: the keys of a map, in the order they were added
    ...
For each i from 1 to 10:                     Note: includes both 1 and 10
    ...
```

A name takes `is` even if it is plural: `scores is a new List of Number.` It lives until its block ends. It cannot be introduced twice, and a loop value cannot be changed.

## Expressions

From tightest to loosest:

1. `the noun of value`, with one simple value after each preposition. Use parentheses for anything longer: `the factorial of (n minus 1)`.
2. `times`, `divided by`, `modulo`
3. `plus`, `minus`
4. `followed by` joins text. A Number or Truth is converted.
5. `is`, `is not`, `is greater than`, `is less than`, `is at least`, `is at most`, `is empty`, `is not prime`. A chain groups to the left: `n is prime is not true`.
6. `not`
7. `and`, `or`. Mixing them needs parentheses. The right side runs only if it is needed.

A preposition belongs to the nearest noun that can take it.

To choose items from a list, write `that are` and an adjective or comparison. The result is a new list:

```
winners is the players that are victorious.
The program prints the length of the scores that are at least 50.
For each word in the words that are not empty:
low is the scores that are greater than 0 and are less than 10.
```

To take a part of each item, or any other noun of it, write `of each`. The result is again a new list:

```
names is the name of each player in players.
best is the name of each player in players that are victorious.
sum is the total of the score of each player in players.
all is the value of each name in ages.       Note: every value of a map
```

`that` belongs to the nearest phrase that begins with `the`, so `the badges of player that are long` is about the badges. Parentheses show another list: `(the lines of the input of the program) that are not empty`. A comparison here takes one simple value: `that are less than (limit minus 1)`.

New values: `a new Map of Text to Number`, `a new List of Number`, `a new List of Number with 1, 2, 3`, `a new Point with x 1 and y 2`. A new thing needs all of its parts.

Text escapes: `\n \r \t \" \\`.

## Meaning

- A `Number` is a whole number of 64 bits. Overflow and division by zero stop the program with a message. Division drops the fraction, and `modulo` takes the sign of the left side.
- **Positions start at 1.** A position outside a list or text stops the program with a message.
- Text is UTF-8, cannot be changed, and is measured in bytes. `is` compares the content of text.
- The keys of a map are Text or Number. Reading a key that is missing stops the program with a message, so check with `is containing` or use `starts`.
- Sorting changes the list itself, and works by any Number or Text. Items that tie keep their order, so to break ties, sort by the least important value first. Sort the keys of a map by its values with `The program sorts names by falling value in ages.`
- Lists, maps and things are shared, not copied. `is` asks whether both sides are the same one.
- There is no null. To express "maybe none", use an empty list.
- Memory is reclaimed automatically. There is nothing to free.

## Built in

| Phrase | Result |
|---|---|
| `the length of list`, `the length of map`, `the length of text` | Number |
| `the item of list at n` | the item |
| `the value of key in map` | the value |
| `the keys of map` | a new list |
| `list is empty`, `map is empty`, `text is empty` | Truth |
| `list is containing item`, `map is containing key`, `text is containing part` | Truth |
| `the byte of text at n`, `the character of code` | Number, Text |
| `the text of number`, `the text of truth` | Text |
| `the number of text`, `text is numeric` | Number, Truth |
| `the slice of text from a-start to a-finish` | Text, both ends included |
| `the position of part in text` | Number, 0 if absent |
| `the pieces of text by separator`, `the lines of text` | List of Text |
| `the joining of texts with separator` | Text |
| `text is starting with part`, `text is ending with part`, `text is matching part at n` | Truth |
| `the order of first and second` | Number: -1, 0 or 1, for texts |
| `the minimum of x and y`, `the maximum of x and y` | Number |
| `the total of numbers` | Number |
| `n is divisible by d` | Truth |
| `the arguments of the program` | List of Text |
| `the line of the program`, `the input of the program` | Text: the next line, or everything |
| `the program is exhausted` | Truth: no input is left. Check it before reading: `While the program is not exhausted:` |
| `the contents of path`, `path is readable` | Text, Truth |
| `the embedding of "file.txt"` | Text, read while compiling |

| Sentence | Effect |
|---|---|
| `The program prints value.` | Writes a Text, Number or Truth and a new line |
| `The program writes text.` | Writes without a new line |
| `The program reports text.` | Writes a line to standard error |
| `The program reverses list.` | Turns the order of a list around |
| `The program saves text to path.` | Writes a file, from a Text or a List of Number (bytes) |
| `The program exits with code.` | Ends the program |
| `The program fails with text.` | Reports the text and exits with 1 |

## Worked programs

```
Note: Reads one number per line and prints how many there are, their sum and the largest.

The program runs:
    count is 0.
    sum is 0.
    largest is 0.
    While the program is not exhausted:
        value is the number of the line of the program.
        If count is 0 or value is greater than largest:
            largest becomes value.
        count grows by 1.
        sum grows by value.
    The program prints "count " followed by count.
    The program prints "sum " followed by sum.
    The program prints "largest " followed by largest.
```

```
Note: Says for each line whether it reads the same backwards.

The backwards of a Text called text is a Text:
    letters is a new List of Text.
    size is the length of text.
    For each i from 1 to size:
        letters gains the character of (the byte of text at (size minus i plus 1)).
    The answer is the joining of letters with "".

A Text called text is symmetrical:
    The answer is text is the backwards of text.

The program runs:
    For each line in the lines of the input of the program:
        If line is symmetrical:
            The program prints line followed by ": yes".
        Otherwise:
            The program prints line followed by ": no".
```

```
Note: Prints the prime numbers up to the number on the first line, on one line.

The primes of a Number called limit is a List of Number:
    crossed is a new List of Truth.
    For each i from 1 to limit:
        crossed gains false.
    result is a new List of Number.
    For each i from 2 to limit:
        If the item of crossed at i is false:
            result gains i.
            multiple is i times i.
            While multiple is at most limit:
                The item of crossed at multiple becomes true.
                multiple grows by i.
    The answer is result.

The program runs:
    limit is the number of the line of the program.
    words is a new List of Text.
    For each prime in the primes of limit:
        words gains the text of prime.
    The program prints the joining of words with " ".
```

```
Note: Keeps books that people borrow. Commands: "add TITLE COPIES", "borrow TITLE", "return TITLE".
Note: At the end it lists the books, the most borrowed first.

A Book has a Text called title, a Number called copies, and a Number called lent.

A Book called book is available:
    The answer is the lent of book is less than the copies of book.

A Book called book leaves:
    If book is not available:
        The program prints "no copies of " followed by the title of book.
        The work ends.
    The lent of book grows by 1.

The program runs:
    books is a new Map of Text to Book.
    For each line in the lines of the input of the program:
        words is the pieces of line by " ".
        command is the item of words at 1.
        title is the item of words at 2.
        If command is "add":
            The value of title in books becomes a new Book with title title, copies the number of the item of words at 3, and lent 0.
        Otherwise, if books is not containing title:
            The program prints "no such book: " followed by title.
        Otherwise, if command is "borrow":
            (the value of title in books) leaves.
        Otherwise:
            book is the value of title in books.
            The lent of book shrinks by 1.
    shelf is a new List of Book.
    For each title in books:
        shelf gains the value of title in books.
    The program sorts shelf by title.
    The program sorts shelf by falling lent.
    For each book in shelf:
        The program prints the title of book followed by " " followed by the lent of book followed by "/" followed by the copies of book.
```

```
Note: Prints a multiplication table with aligned columns. The input is its size.

The padding of a Text called text to a Number called width is a Text:
    result is text.
    While the length of result is less than width:
        result becomes " " followed by result.
    The answer is result.

The program runs:
    size is the number of the line of the program.
    grid is a new List of List of Number.
    For each row from 1 to size:
        cells is a new List of Number.
        For each column from 1 to size:
            cells gains row times column.
        grid gains cells.
    width is the length of the text of (size times size).
    For each cells in grid:
        words is a new List of Text.
        For each cell in cells:
            words gains the padding of (the text of cell) to width.
        The program prints the joining of words with " ".
```

```
Note: The first line holds numbers in rising order. For each later line, prints the place of that number, or "absent".

The numbers of a Text called line is a List of Number:
    result is a new List of Number.
    For each word in the pieces of line by " ":
        If word is not empty:
            result gains the number of word.
    The answer is result.

The place of a Number called wanted in a List of Number called values is a Number:
    low is 1.
    high is the length of values.
    While low is at most high:
        middle is (low plus high) divided by 2.
        value is the item of values at middle.
        If value is wanted:
            The answer is middle.
        If value is less than wanted:
            low becomes middle plus 1.
        Otherwise:
            high becomes middle minus 1.
    The answer is 0.

The program runs:
    values is the numbers of the line of the program.
    While the program is not exhausted:
        place is the place of (the number of the line of the program) in values.
        If place is 0:
            The program prints "absent".
        Otherwise:
            The program prints place.
```

```
Note: Moves a robot by letters: L and R turn, F goes forward. Other letters are skipped. Prints where it ends.

A Robot has a Number called x, a Number called y, a Number called x-step, and a Number called y-step.

A Robot called robot turns left:
    old is the x-step of robot.
    The x-step of robot becomes 0 minus the y-step of robot.
    The y-step of robot becomes old.

A Robot called robot moves a Number called distance:
    The x of robot grows by the x-step of robot times distance.
    The y of robot grows by the y-step of robot times distance.

A Robot called robot obeys a Text called letter:
    If letter is "L":
        robot turns left.
    Otherwise, if letter is "R":
        For each i from 1 to 3:
            robot turns left.
    Otherwise, if letter is "F":
        robot moves 1.

The program runs:
    robot is a new Robot with x 0, y 0, x-step 0, and y-step 1.
    orders is the line of the program.
    For each i from 1 to the length of orders:
        robot obeys the slice of orders from i to i.
    The program prints the x of robot followed by " " followed by the y of robot.
```
