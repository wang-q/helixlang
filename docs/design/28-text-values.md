# 把文字图元作为表达式的值

试点选 `text`。文字放在路径中点时，一条管道可以先求位置，再给文字垫底色。
同一段文字画在两处，还可以检验后一次改色会不会影响前一次。试点结束后，其他图形也采用了[同一套构造与绘制规则](29-drawing-values.md)。

## 管道接收什么

旧图稿中的 `text [0,0] "abc" | upper();` 把 `"abc"` 交给 `upper`。如果只把末尾的调用换成
`bg()`，传过去的仍然是字符串。现在写 `text([0,0],"abc" | upper())` 可以保留大写转换。
要把位置和正文一起交给下一步，先用 `text(@p,@body)`
把两项组成一个值。

```hxs
draw rect([40,48]) | size([64,32]) | name("load") | text("读入") | fill("track") | stroke("border");
draw point([184,48],"elbow1");
draw line("load","elbow1",[184,8]) | stroke("accent") | arrow("end");
draw "load"
    | anchor("east")
    | lerp("elbow1",0.5)
    | offset([0,8])
    | text("解析")
    | anchor("base")
    | bg()
    | inset(4)
    | color("warm");
```

第一个 `anchor` 从形状名取出右边中点。第二个 `anchor` 收到一个文字图元，把基线中点
放在算得的位置。两次调用的首参类型不同。管道和嵌套调用都按 HelixExpr 的规则传参。

## 构造与绘制

构造函数只需要位置和正文。图形名、路径位置和 `ink` 的解析时机沿用[数组坐标](27-array-coordinates.md)。
一条 `draw` 语句读取一个值，使用这条语句所在的坐标系、间距和图层。源位置也记在 `draw` 上。
单独返回图元、把它绑定给名字或把它放进数组都不作图。

```hxs
(g => @g | anchor("center") | bg() | inset(4)) as @tag;
text([40,20],"A") | @tag() | color("accent") as @a;
draw @a | offset([80,0]) | color("warm");
draw @a;
@a:color
```

先画的 A 向右移了 80，后画的 A 仍在原位。文件返回 `"accent"`。每次调用只更改返回值上的一项。
同名选项连续调用时，第二次收到的是第一次的结果，可以替换已有的值。
试点中并列同名键取第一项的旧语句已移除，改写时要保留原来生效的那一项。

## 实现与复核

- 文字图元使用 HelixExpr 的记录，字段和函数见[语言规范](../HELIXLANG.md#文字图元的管道)。
  宿主传入的记录和表达式产生的记录都要检查。未识别的字段、重复字段、类型不符都报错。
- `draw` 将记录转成现有的 `Stmt::Text`，沿用标签格式、字宽、底框和旋转限制。
  各选项的值在调用时检查。需要同时读几项或查看外层组的限制在绘制时检查。
- 在[文字图元测试](../../tests/text_values.rs)里对照直接调用、管道、绑定和循环的
  SVG，核对返回值、源位置与报错。给位置分组可以写 `draw text(([0,0]),"A");`。
