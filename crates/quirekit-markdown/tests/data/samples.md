<!-- sample: frontmatter -->
---
title: 标题
tags: [a, b]
---

# 正文

---
不是元数据
---
<!-- sample: frontmatter with plus signs -->
+++
title = 'x'
+++
text
<!-- sample: unclosed frontmatter -->
---
title: x

# not a heading
<!-- sample: frontmatter only at the start -->
text

---
a: b
---
<!-- sample: inline math -->
公式 $x^2$ 与 $ y $，价格 $5 and $10，$2+2=4$，$5$，\$x$，`$x$`，$a\$b$，$$no$，$未闭合
换行 $a
b$ 结束 $中文$。
<!-- sample: display math -->
$$
\frac{a}{b}
$$

$$E=mc^2$$

> $$
> x + y
> $$

> $$x^2$$

- $$x^2$$
- $$
  a
  $$

text $$x$$

$$x$$ trailing

$$ $$

$$x\\$$

$$x\$$

    $$code$$
<!-- sample: display math ended by its container -->
> $$
> x
text

- $$
  y
z
<!-- sample: unclosed display math -->
$$
x^2

y
<!-- sample: footnotes -->
正文[^1]与[^长标签]，^[行内 **脚注** [link](/x) `]` and \] escaped] 之后，\[^1]，`[^1]`，^[未闭合

[^1]: 第一段
惰性续行

    第二段 **粗体**

    - 列表

    ```js
    code()
    ```

[^长标签]: 另一个[^1]
[^empty]:
外面
<!-- sample: footnotes in containers -->
> [^a]: first
>
>     > quote

- [^a]: first

      - inner

end
<!-- sample: marks -->
H~2~O, 19^th^, ~~deleted~~, ++**inserted**++, ==*marked*==, ~a b~, ^a\^b^
\++x++ \==x== ===no=== +++no+++ ==open ++open ~~~no~~~ ~~a~b~~
中文==高亮==中文++插入++中文~~删除~~中文
<!-- sample: containers -->
::: warning 注意 **事项** <b>原文</b>  
*正文*
:::

:::tip
紧贴
:::

:::: details 外层
::: note 内层
- 列表
:::
```text
:::
```
::::

::: unknown
text
:::

::: info
未闭合
<!-- sample: containers in containers -->
> ::: details 更多信息
> body
> :::

- ::: tip
  body
  :::
  after

text
::: danger
interrupts
:::::

    ::: tip
<!-- sample: definitions -->
Term 1
: first
lazy continuation

    second **paragraph**

    - child

    ```js
    code()
    ```

Term 2
~ next
~ another

outside
<!-- sample: definitions after a blank line -->
Term

: definition

> Term
>
> : definition

- Term

  : definition

paragraph
second line

: literal

Term


: literal

: orphan
<!-- sample: definitions in containers -->
> 术语 *强调*
> : 说明 [x]

- Term
  : description
  : another

[x]: /y
<!-- sample: references -->
[foo][bar][baz] [文档][api] [x] ![图][API] [*a* b][] [c [d] e] [foo](/url) [foo](bad url) [x]: no

*a [b* c] ![*alt*] [未定义] [a\]b]

# 标题 [api] [没有]

| [api] | [none] |
| --- | --- |
| [x][api] | ![x] |

[baz]: /target
[api]: </first> "标题"
[api]: /second
[a\]b]: /z
[multi
line]: /url
'title
over lines'

> [x]: /quoted
> "title"

[ empty]: 
/dest
text
<!-- sample: references that do not resolve -->
[a](<b "c") [a](b "c) [a](b(c) [[a]] [[a]](b) ![[a]](b) [a][b [c]
[^^a] [] [](x) [ ] [a][] ! [b]
<!-- sample: callouts -->
> [!NOTE]
> 内容 **粗体**

> [!warning]
> lower case

> [!TIP] title
> x
<!-- sample: diagrams and code -->
```mermaid
graph TD
  A --> B
```

~~~ts title="a.ts"
const a = `x`;

~~~

````md
```js
```
````

``` a`b
```

  ```
    indented
   ```
<!-- sample: unclosed code -->
```rust
fn main() {

<!-- sample: tables -->
| 名称 | 值 |
| :-- | --: |
| `a|b` | \| |
| 一 |
| 1 | 2 | 3 |
text after

a | b
- | -
1 | **2**

| a | b |
| --- |
| c |

> | a |
> | - |
> | b |

para
| a | b |
|---|:-:|
| c | d |
<!-- sample: table with trailing space in the delimiter row -->
| a | b |
| --- | --- | 
| c | d |
<!-- sample: tasks -->
- [ ] 待办
- [x] 完成 **粗体**
- [X] 大写
- [x]no space
- [ ]
1. [ ] 编号

[ ] 不在列表里
<!-- sample: Chinese punctuation around emphasis -->
**注意：**后面，**“引号”**后，*（括号）*中文，**中文**，中**文**中，_下划线_中文，中文_下划线_，**Rust。**Next
***三重***，**a*b**c*，**a *b* c**，****四个****
<!-- sample: emoji and surrogates -->
👨‍👩‍👧 **😀粗体😀** 😀*a*😀 `😀` [😀](/😀) :smile: 𠮷*𠮷*𠮷 e\u0301
- 😀 item
  - 🎉 nested

> 🙂 quote
<!-- sample: addresses -->
www.example.com https://example.com/a_(b)?c=d&amp; http://a.b.c.d:80/x, http://localhost/x
见https://example.com/路径，后面 (https://example.com) **https://example.com**
a.b+c@example.com mailto:a@b.co xmpp:a@b.co/res@x a@b.c_ a@b. <https://x.y/z> <a@b.co> <mailto:x>
[https://a.com/[x] y](/z) www.a_b.com a@b.com.
<!-- sample: HTML -->
<div align="center">
  <b>x</b>
</div>

<!-- 注释 -->

<?php echo 1 ?>

<![CDATA[ x ]]>

<!DOCTYPE html>

<script>
x

y
</script>

a <br/> b <span class="x" data-y=z>c</span> <!-- c --> <? p ?> </b > <a b = 'c' / > <1> < a> <a b=>

<custom-tag a="b">
text

<custom-tag a="b"> not alone
<!-- sample: lists -->
1. 一
2. 二

   续段
   - 嵌套
     1. 更深

       段
3) 换分隔符
+ a
- b
* c

-
  text
-

  not in item

10. ten
1234567890. too long
<!-- sample: list loose and lazy -->
- a
lazy
  - b

    c
 - d
   > quote
   lazy

  ***
- - - x
- * * *
<!-- sample: quotes -->
> a
b
> # h
>> nested
> back

>no space
>	tab
> - item
>   more
> 
> end
<!-- sample: headings -->
# a #
## b ##  
###c
####### seven
#	tab
#
# #
标题
===
多行
标题
---
- a
---
> a
---
<!-- sample: breaks -->
a  
b\
c   
   d 
e `x  
y`

***
- - -
_ _ _
--
<!-- sample: entities and escapes -->
&amp; &#35; &#x1F600; &nosemi &unknown; &; \* \中 \\ \
end
<!-- sample: indented code -->
    code
  
      more


    end
text
    not code

- item

      code in item

  	tab
<!-- sample: tabs -->
-	a
	b

		code

>	- x
>		y
<!-- sample: blank -->

   
	
<!-- sample: other white space -->
a b　全角　空格 ** a ** **a ** ** b**　**c**
