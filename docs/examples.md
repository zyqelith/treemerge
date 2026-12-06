# Examples and Conflict Resolution

## Independent additions

BASE:

```python
def original():
    return 0
```

OURS adds `ours`; THEIRS adds `theirs` at the same original location. The
semantic IDs differ, so both declarations survive without conflict:

```python
def original():
    return 0

def ours():
    return 1

def theirs():
    return 2
```

## Independent edits

If OURS changes `first` and THEIRS changes `second`, each modified declaration
is selected independently. No line-based whole-file conflict is needed.

## True intra-function conflict

```python
def calculate():
<<<<<<< ours
    return 10
=======
    return 100
>>>>>>> theirs

def stable():
    return 2
```

Resolve by editing the conflicted function, removing all marker lines, and
choosing or combining the intended logic:

```python
def calculate():
    return 110
```

Then run:

```sh
python -m py_compile path/to/file.py
git diff --check
git add path/to/file.py
```

Run the target project's complete tests before committing.

## Import deduplication

These JavaScript imports have the same normalized semantic identity:

```javascript
import value from "value";
import value from 'value'
```

When both sides add the same logical import, treemerge emits one copy and
prefers OURS presentation. It does not combine different imported symbols or
aliases unless their normalized IDs match.

## Decorated Python declarations

A decorator belongs to its function or class:

```python
@cache
def expensive():
    return compute()
```

The decorator and definition move and merge as one semantic unit. Independent
changes to another decorated declaration do not conflict with it.

## Delete-versus-edit

If one branch deletes a function while the other changes its body, treemerge
reports a conflict. Do not choose deletion or modification automatically without
understanding the call sites and intended behaviour.

## Review checklist

After every merge:

1. inspect `git diff`;
2. search for remaining conflict markers;
3. confirm expected declarations and imports are present;
4. compile or parse the affected files;
5. run relevant tests and then the broader project suite;
6. review behavioural changes, not only textual correctness.
