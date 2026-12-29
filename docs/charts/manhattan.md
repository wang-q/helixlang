# 曼哈顿图

[位点坐标](../INTEGRATIONS.md#显著性与位点)按声明长度拼接。下图使用模拟的局部位置和原始概率 p。横坐标单位为 Mb，纵坐标为 −log₁₀(p)。[百万位点](../maintenance/large-data-graphics.md#百万位点)给出数值列制表和绘制命令。

## 保留没有观测的组

四组长度依次为 40、30、35、25，间隔为 4。第二组没有观测，第三组仍从 78 开始。它的首个位点在 80，末个位点在 113。橙线对应 p 等于 10⁻⁷。

```hxs
import("plot.hxs") as @plot;
draw rect([-36,-42],[450,244],fill="bg",stroke="none");
[[40,[[0,0.1],[12,0.0001],[17,0.001],[30,0.01]]],[30,[]],
 [35,[[2,0.1],[12,0.00000001],[16,0.000001],[35,0.01]]],
 [25,[[1,0.001],[11,0.01],[20,0.0001]]]] as @groups;
map(@groups,g=>first(@g)) as @lengths;
@plot:layout:offsets(@lengths,4) as @starts;
each zip_strict(@starts,@lengths,range(1,5)) as [@x,@w,@id] {
    draw rect([3*@x,0],[3*(@x+@w),210],fill="#1b2b40",stroke="none");
    draw text([3*(@x+@w/2),-17],fmt("Chr %(@id)"),anchor="center",size=12);
}
each [0,2,4,6,8,10] as @y {
    draw line([0,21*@y],[426,21*@y],stroke="#354458");
    draw text([-8,21*@y],str(@y),anchor="east",size=11);
}
draw text([0,227],"-log10(p)",anchor="west",size=12);
draw line([0,147],[426,147],stroke="#ffac79");
each @plot:layout:sites(@groups,4) as [@x,@y,@band] {
    draw circle([3*@x,21*@y],4,fill=item(["#68d2bb","#95acff"],@band),stroke="none");
}
```

<!-- fig manhattan-gap -->

## 在相同量程上比较峰高

每 Mb 放三个点，第二组和第四组各有一簇高点。最高点分别在局部位置 11 和 16，只有第二组越过橙线。

```hxs
import("plot.hxs") as @plot;
draw rect([-36,-42],[450,244],fill="bg",stroke="none");
map([[40,0,0],[30,11,9],[35,0,0],[25,16,6]],([w,peak,h])=>[
    @w,map(range(0,3*@w),i=>[@i/3,pow(10,-max([0.3+(@i*31%53)/17,@h-abs(@i/3-@peak)*1.8]))])
]) as @groups;
map(@groups,g=>first(@g)) as @lengths;
@plot:layout:offsets(@lengths,4) as @starts;
each zip_strict(@starts,@lengths,range(1,5)) as [@x,@w,@id] {
    draw rect([3*@x,0],[3*(@x+@w),210],fill="#1b2b40",stroke="none");
    draw text([3*(@x+@w/2),-17],fmt("Chr %(@id)"),anchor="center",size=12);
}
each [0,2,4,6,8,10] as @y {
    draw line([0,21*@y],[426,21*@y],stroke="#354458");
    draw text([-8,21*@y],str(@y),anchor="east",size=11);
}
draw text([0,227],"-log10(p)",anchor="west",size=12);
draw line([0,147],[426,147],stroke="#ffac79");
each @plot:layout:sites(@groups,4) as [@x,@y,@band] {
    draw circle([3*@x,21*@y],2,fill=item(["#68d2bb","#95acff"],@band),stroke="none");
}
```

<!-- fig manhattan-peaks -->
