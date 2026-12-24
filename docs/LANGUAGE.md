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
    The program prints "Total: " followed by the total of expenses.

An Expense called expense is larger than a Number called amount:
    The answer is the cents of expense is greater than amount.

The total of a List of Expense called expenses is a Number:
    sum is 0.
    For each expense in expenses:
        sum becomes sum plus the cents of expense.
    The answer is sum.
```

## Rules of form

- A sentence is **subject, verb, object**, and ends with a period. It may continue over several lines.
- A line that ends with a colon owns the block below it, indented by four spaces.
- Declarations start at the left margin, in any order. `The program runs:` is where the program begins.
- Types begin with a capital letter: `Number`, `Text`, `Truth`, `List of Number`, `Expense`. Other names are lower case and may contain hyphens. The first word of a sentence may be capitalized anyway.
- `the` before a plain name is optional: `total` and `the total` are the same.
- `Note:` at the start of a sentence makes the rest of the line a comment.
- There are no operator symbols.
- These words cannot be names: `an the is becomes and or not if otherwise while for of new true false program answer work loop`, and the prepositions listed below.

## Declarations

| To define | Write |
|---|---|
| A thing | `A Point has a Number called x and a Number called y.` |
| A verb (acts, no answer) | `An Account called payee receives a Number called amount from an Account called payer:` |
| A verb of the program | `The program greets a Text called name:` |
| A noun (answers with a value) | `The distance of a Point called start to a Point called finish is a Number:` |
| An adjective (answers with a Truth) | `A Number called n is prime:` or `A Shape called shape is wider than a Shape called other:` |
| A global value | `The limit is 10.` |
| Another file | `The program uses "shapes.epp".` |

- Verbs end in `s`. The words that carry extra values are: `to from in into with at by on onto for as under over than`, and for nouns also `and`.
- Verbs, nouns and adjectives may have several words: `The roman numeral of a Number called n is a Text:`, `A Scanner called scanner skips spaces:`. Do not use articles or prepositions inside such a name.
- The name of a value, a part or a global is always one word. Join words with a hyphen: `unit-price`.
- One word can have several definitions with different types or prepositions. The types must match exactly.
- A global value cannot depend on your own nouns or adjectives.

## Sentences

```
total is 0.                                  Note: introduces a name
total becomes total plus 1.                  Note: changes it
The x of point becomes 5.
The item of numbers at 1 becomes 9.
payee receives 10 from payer.                Note: uses a verb
numbers gains 5.                             Note: adds to the end of a list
numbers shrinks to 2.                        Note: keeps the first 2 items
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
For each i from 1 to 10:                     Note: includes both 1 and 10
    ...
```

A name lives until its block ends. It cannot be introduced twice, and a loop value cannot be changed.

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

New values: `a new List of Number`, `a new List of Number with 1, 2, 3`, `a new Point with x 1 and y 2`. A new thing needs all of its parts.

Text escapes: `\n \r \t \" \\`.

## Meaning

- A `Number` is a whole number of 64 bits. Overflow and division by zero stop the program with a message. Division drops the fraction, and `modulo` takes the sign of the left side.
- **Positions start at 1.** A position outside a list or text stops the program with a message.
- Text is UTF-8, cannot be changed, and is measured in bytes. `is` compares the content of text.
- Lists and things are shared, not copied. `is` asks whether both sides are the same one.
- There is no null. To express "maybe none", use an empty list.
- Memory is not reclaimed until the program ends.

## Built in

| Phrase | Result |
|---|---|
| `the length of list`, `the length of text` | Number |
| `the item of list at n` | the item |
| `list is empty`, `text is empty` | Truth |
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
| `The program saves text to path.` | Writes a file, from a Text or a List of Number (bytes) |
| `The program exits with code.` | Ends the program |
| `The program fails with text.` | Reports the text and exits with 1 |
