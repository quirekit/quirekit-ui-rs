The format is now consistent, and the text has not changed.

### What changed

1. All third-level headings are **Heiti at 14 pt** with 12 pt before
2. Tables 3 and 7 have solid borders of 0.5 pt
3. Captions moved below the figures, with new numbers

> Table 9 has merged cells and was not changed. Please take a look at it.

The water quality index was checked again with this formula and matches:

$$
P = \frac{1}{n}\sum_{i=1}^{n}\frac{C_i}{S_i}
$$

To check it again, run:

```python
def index(values, limits):
    """Return the average of the ratios."""
    return sum(v / s for v, s in zip(values, limits)) / len(values)
```
