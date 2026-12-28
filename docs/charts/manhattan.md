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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-36 -244 486 286" width="486" height="286">
<rect x="-36" y="-244" width="486" height="286" rx="0" fill="#04060a"/>
<rect x="0" y="-210" width="120" height="210" rx="0" fill="#1b2b40"/>
<text x="60" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 1</text>
<rect x="132" y="-210" width="90" height="210" rx="0" fill="#1b2b40"/>
<text x="177" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 2</text>
<rect x="234" y="-210" width="105" height="210" rx="0" fill="#1b2b40"/>
<text x="286.5" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 3</text>
<rect x="351" y="-210" width="75" height="210" rx="0" fill="#1b2b40"/>
<text x="388.5" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 4</text>
<path d="M 0 -0 L 426 -0" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -42 L 426 -42" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-37.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -84 L 426 -84" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-79.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -126 L 426 -126" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-121.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -168 L 426 -168" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-163.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -210 L 426 -210" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-205.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<text x="0" y="-222.2" textLength="47.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">-log10(p)</text>
<path d="M 0 -147 L 426 -147" fill="none" stroke="#ffac79" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-21" r="4" fill="#68d2bb"/>
<circle cx="36" cy="-84" r="4" fill="#68d2bb"/>
<circle cx="51" cy="-63" r="4" fill="#68d2bb"/>
<circle cx="90" cy="-42" r="4" fill="#68d2bb"/>
<circle cx="240" cy="-21" r="4" fill="#68d2bb"/>
<circle cx="270" cy="-168" r="4" fill="#68d2bb"/>
<circle cx="282" cy="-126" r="4" fill="#68d2bb"/>
<circle cx="339" cy="-42" r="4" fill="#68d2bb"/>
<circle cx="354" cy="-63" r="4" fill="#95acff"/>
<circle cx="384" cy="-42" r="4" fill="#95acff"/>
<circle cx="411" cy="-84" r="4" fill="#95acff"/>
</svg>
<!-- /fig -->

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
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-36 -244 486 286" width="486" height="286">
<rect x="-36" y="-244" width="486" height="286" rx="0" fill="#04060a"/>
<rect x="0" y="-210" width="120" height="210" rx="0" fill="#1b2b40"/>
<text x="60" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 1</text>
<rect x="132" y="-210" width="90" height="210" rx="0" fill="#1b2b40"/>
<text x="177" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 2</text>
<rect x="234" y="-210" width="105" height="210" rx="0" fill="#1b2b40"/>
<text x="286.5" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 3</text>
<rect x="351" y="-210" width="75" height="210" rx="0" fill="#1b2b40"/>
<text x="388.5" y="21.8" textLength="27.29" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="middle">Chr 4</text>
<path d="M 0 -0 L 426 -0" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -42 L 426 -42" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-37.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -84 L 426 -84" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-79.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">4</text>
<path d="M 0 -126 L 426 -126" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-121.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">6</text>
<path d="M 0 -168 L 426 -168" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-163.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">8</text>
<path d="M 0 -210 L 426 -210" fill="none" stroke="#354458" stroke-width="1" stroke-miterlimit="10"/>
<text x="-8" y="-205.6" textLength="11.46" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">10</text>
<text x="0" y="-222.2" textLength="47.15" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#f2f7ff" text-anchor="start">-log10(p)</text>
<path d="M 0 -147 L 426 -147" fill="none" stroke="#ffac79" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-6.3" r="2" fill="#68d2bb"/>
<circle cx="1" cy="-44.59" r="2" fill="#68d2bb"/>
<circle cx="2" cy="-17.42" r="2" fill="#68d2bb"/>
<circle cx="3" cy="-55.71" r="2" fill="#68d2bb"/>
<circle cx="4" cy="-28.54" r="2" fill="#68d2bb"/>
<circle cx="5" cy="-66.83" r="2" fill="#68d2bb"/>
<circle cx="6" cy="-39.65" r="2" fill="#68d2bb"/>
<circle cx="7" cy="-12.48" r="2" fill="#68d2bb"/>
<circle cx="8" cy="-50.77" r="2" fill="#68d2bb"/>
<circle cx="9" cy="-23.59" r="2" fill="#68d2bb"/>
<circle cx="10" cy="-61.89" r="2" fill="#68d2bb"/>
<circle cx="11" cy="-34.71" r="2" fill="#68d2bb"/>
<circle cx="12" cy="-7.54" r="2" fill="#68d2bb"/>
<circle cx="13" cy="-45.83" r="2" fill="#68d2bb"/>
<circle cx="14" cy="-18.65" r="2" fill="#68d2bb"/>
<circle cx="15" cy="-56.95" r="2" fill="#68d2bb"/>
<circle cx="16" cy="-29.77" r="2" fill="#68d2bb"/>
<circle cx="17" cy="-68.06" r="2" fill="#68d2bb"/>
<circle cx="18" cy="-40.89" r="2" fill="#68d2bb"/>
<circle cx="19" cy="-13.71" r="2" fill="#68d2bb"/>
<circle cx="20" cy="-52.01" r="2" fill="#68d2bb"/>
<circle cx="21" cy="-24.83" r="2" fill="#68d2bb"/>
<circle cx="22" cy="-63.12" r="2" fill="#68d2bb"/>
<circle cx="23" cy="-35.95" r="2" fill="#68d2bb"/>
<circle cx="24" cy="-8.77" r="2" fill="#68d2bb"/>
<circle cx="25" cy="-47.06" r="2" fill="#68d2bb"/>
<circle cx="26" cy="-19.89" r="2" fill="#68d2bb"/>
<circle cx="27" cy="-58.18" r="2" fill="#68d2bb"/>
<circle cx="28" cy="-31.01" r="2" fill="#68d2bb"/>
<circle cx="29" cy="-69.3" r="2" fill="#68d2bb"/>
<circle cx="30" cy="-42.12" r="2" fill="#68d2bb"/>
<circle cx="31" cy="-14.95" r="2" fill="#68d2bb"/>
<circle cx="32" cy="-53.24" r="2" fill="#68d2bb"/>
<circle cx="33" cy="-26.06" r="2" fill="#68d2bb"/>
<circle cx="34" cy="-64.36" r="2" fill="#68d2bb"/>
<circle cx="35" cy="-37.18" r="2" fill="#68d2bb"/>
<circle cx="36" cy="-10.01" r="2" fill="#68d2bb"/>
<circle cx="37" cy="-48.3" r="2" fill="#68d2bb"/>
<circle cx="38" cy="-21.12" r="2" fill="#68d2bb"/>
<circle cx="39" cy="-59.42" r="2" fill="#68d2bb"/>
<circle cx="40" cy="-32.24" r="2" fill="#68d2bb"/>
<circle cx="41" cy="-70.54" r="2" fill="#68d2bb"/>
<circle cx="42" cy="-43.36" r="2" fill="#68d2bb"/>
<circle cx="43" cy="-16.18" r="2" fill="#68d2bb"/>
<circle cx="44" cy="-54.48" r="2" fill="#68d2bb"/>
<circle cx="45" cy="-27.3" r="2" fill="#68d2bb"/>
<circle cx="46" cy="-65.59" r="2" fill="#68d2bb"/>
<circle cx="47" cy="-38.42" r="2" fill="#68d2bb"/>
<circle cx="48" cy="-11.24" r="2" fill="#68d2bb"/>
<circle cx="49" cy="-49.54" r="2" fill="#68d2bb"/>
<circle cx="50" cy="-22.36" r="2" fill="#68d2bb"/>
<circle cx="51" cy="-60.65" r="2" fill="#68d2bb"/>
<circle cx="52" cy="-33.48" r="2" fill="#68d2bb"/>
<circle cx="53" cy="-6.3" r="2" fill="#68d2bb"/>
<circle cx="54" cy="-44.59" r="2" fill="#68d2bb"/>
<circle cx="55" cy="-17.42" r="2" fill="#68d2bb"/>
<circle cx="56" cy="-55.71" r="2" fill="#68d2bb"/>
<circle cx="57" cy="-28.54" r="2" fill="#68d2bb"/>
<circle cx="58" cy="-66.83" r="2" fill="#68d2bb"/>
<circle cx="59" cy="-39.65" r="2" fill="#68d2bb"/>
<circle cx="60" cy="-12.48" r="2" fill="#68d2bb"/>
<circle cx="61" cy="-50.77" r="2" fill="#68d2bb"/>
<circle cx="62" cy="-23.59" r="2" fill="#68d2bb"/>
<circle cx="63" cy="-61.89" r="2" fill="#68d2bb"/>
<circle cx="64" cy="-34.71" r="2" fill="#68d2bb"/>
<circle cx="65" cy="-7.54" r="2" fill="#68d2bb"/>
<circle cx="66" cy="-45.83" r="2" fill="#68d2bb"/>
<circle cx="67" cy="-18.65" r="2" fill="#68d2bb"/>
<circle cx="68" cy="-56.95" r="2" fill="#68d2bb"/>
<circle cx="69" cy="-29.77" r="2" fill="#68d2bb"/>
<circle cx="70" cy="-68.06" r="2" fill="#68d2bb"/>
<circle cx="71" cy="-40.89" r="2" fill="#68d2bb"/>
<circle cx="72" cy="-13.71" r="2" fill="#68d2bb"/>
<circle cx="73" cy="-52.01" r="2" fill="#68d2bb"/>
<circle cx="74" cy="-24.83" r="2" fill="#68d2bb"/>
<circle cx="75" cy="-63.12" r="2" fill="#68d2bb"/>
<circle cx="76" cy="-35.95" r="2" fill="#68d2bb"/>
<circle cx="77" cy="-8.77" r="2" fill="#68d2bb"/>
<circle cx="78" cy="-47.06" r="2" fill="#68d2bb"/>
<circle cx="79" cy="-19.89" r="2" fill="#68d2bb"/>
<circle cx="80" cy="-58.18" r="2" fill="#68d2bb"/>
<circle cx="81" cy="-31.01" r="2" fill="#68d2bb"/>
<circle cx="82" cy="-69.3" r="2" fill="#68d2bb"/>
<circle cx="83" cy="-42.12" r="2" fill="#68d2bb"/>
<circle cx="84" cy="-14.95" r="2" fill="#68d2bb"/>
<circle cx="85" cy="-53.24" r="2" fill="#68d2bb"/>
<circle cx="86" cy="-26.06" r="2" fill="#68d2bb"/>
<circle cx="87" cy="-64.36" r="2" fill="#68d2bb"/>
<circle cx="88" cy="-37.18" r="2" fill="#68d2bb"/>
<circle cx="89" cy="-10.01" r="2" fill="#68d2bb"/>
<circle cx="90" cy="-48.3" r="2" fill="#68d2bb"/>
<circle cx="91" cy="-21.12" r="2" fill="#68d2bb"/>
<circle cx="92" cy="-59.42" r="2" fill="#68d2bb"/>
<circle cx="93" cy="-32.24" r="2" fill="#68d2bb"/>
<circle cx="94" cy="-70.54" r="2" fill="#68d2bb"/>
<circle cx="95" cy="-43.36" r="2" fill="#68d2bb"/>
<circle cx="96" cy="-16.18" r="2" fill="#68d2bb"/>
<circle cx="97" cy="-54.48" r="2" fill="#68d2bb"/>
<circle cx="98" cy="-27.3" r="2" fill="#68d2bb"/>
<circle cx="99" cy="-65.59" r="2" fill="#68d2bb"/>
<circle cx="100" cy="-38.42" r="2" fill="#68d2bb"/>
<circle cx="101" cy="-11.24" r="2" fill="#68d2bb"/>
<circle cx="102" cy="-49.54" r="2" fill="#68d2bb"/>
<circle cx="103" cy="-22.36" r="2" fill="#68d2bb"/>
<circle cx="104" cy="-60.65" r="2" fill="#68d2bb"/>
<circle cx="105" cy="-33.48" r="2" fill="#68d2bb"/>
<circle cx="106" cy="-6.3" r="2" fill="#68d2bb"/>
<circle cx="107" cy="-44.59" r="2" fill="#68d2bb"/>
<circle cx="108" cy="-17.42" r="2" fill="#68d2bb"/>
<circle cx="109" cy="-55.71" r="2" fill="#68d2bb"/>
<circle cx="110" cy="-28.54" r="2" fill="#68d2bb"/>
<circle cx="111" cy="-66.83" r="2" fill="#68d2bb"/>
<circle cx="112" cy="-39.65" r="2" fill="#68d2bb"/>
<circle cx="113" cy="-12.48" r="2" fill="#68d2bb"/>
<circle cx="114" cy="-50.77" r="2" fill="#68d2bb"/>
<circle cx="115" cy="-23.59" r="2" fill="#68d2bb"/>
<circle cx="116" cy="-61.89" r="2" fill="#68d2bb"/>
<circle cx="117" cy="-34.71" r="2" fill="#68d2bb"/>
<circle cx="118" cy="-7.54" r="2" fill="#68d2bb"/>
<circle cx="119" cy="-45.83" r="2" fill="#68d2bb"/>
<circle cx="132" cy="-6.3" r="2" fill="#95acff"/>
<circle cx="133" cy="-44.59" r="2" fill="#95acff"/>
<circle cx="134" cy="-17.42" r="2" fill="#95acff"/>
<circle cx="135" cy="-55.71" r="2" fill="#95acff"/>
<circle cx="136" cy="-28.54" r="2" fill="#95acff"/>
<circle cx="137" cy="-66.83" r="2" fill="#95acff"/>
<circle cx="138" cy="-39.65" r="2" fill="#95acff"/>
<circle cx="139" cy="-12.48" r="2" fill="#95acff"/>
<circle cx="140" cy="-50.77" r="2" fill="#95acff"/>
<circle cx="141" cy="-23.59" r="2" fill="#95acff"/>
<circle cx="142" cy="-61.89" r="2" fill="#95acff"/>
<circle cx="143" cy="-34.71" r="2" fill="#95acff"/>
<circle cx="144" cy="-7.54" r="2" fill="#95acff"/>
<circle cx="145" cy="-45.83" r="2" fill="#95acff"/>
<circle cx="146" cy="-18.65" r="2" fill="#95acff"/>
<circle cx="147" cy="-56.95" r="2" fill="#95acff"/>
<circle cx="148" cy="-29.77" r="2" fill="#95acff"/>
<circle cx="149" cy="-68.06" r="2" fill="#95acff"/>
<circle cx="150" cy="-40.89" r="2" fill="#95acff"/>
<circle cx="151" cy="-13.71" r="2" fill="#95acff"/>
<circle cx="152" cy="-52.01" r="2" fill="#95acff"/>
<circle cx="153" cy="-37.8" r="2" fill="#95acff"/>
<circle cx="154" cy="-63.12" r="2" fill="#95acff"/>
<circle cx="155" cy="-63" r="2" fill="#95acff"/>
<circle cx="156" cy="-75.6" r="2" fill="#95acff"/>
<circle cx="157" cy="-88.2" r="2" fill="#95acff"/>
<circle cx="158" cy="-100.8" r="2" fill="#95acff"/>
<circle cx="159" cy="-113.4" r="2" fill="#95acff"/>
<circle cx="160" cy="-126" r="2" fill="#95acff"/>
<circle cx="161" cy="-138.6" r="2" fill="#95acff"/>
<circle cx="162" cy="-151.2" r="2" fill="#95acff"/>
<circle cx="163" cy="-163.8" r="2" fill="#95acff"/>
<circle cx="164" cy="-176.4" r="2" fill="#95acff"/>
<circle cx="165" cy="-189" r="2" fill="#95acff"/>
<circle cx="166" cy="-176.4" r="2" fill="#95acff"/>
<circle cx="167" cy="-163.8" r="2" fill="#95acff"/>
<circle cx="168" cy="-151.2" r="2" fill="#95acff"/>
<circle cx="169" cy="-138.6" r="2" fill="#95acff"/>
<circle cx="170" cy="-126" r="2" fill="#95acff"/>
<circle cx="171" cy="-113.4" r="2" fill="#95acff"/>
<circle cx="172" cy="-100.8" r="2" fill="#95acff"/>
<circle cx="173" cy="-88.2" r="2" fill="#95acff"/>
<circle cx="174" cy="-75.6" r="2" fill="#95acff"/>
<circle cx="175" cy="-63" r="2" fill="#95acff"/>
<circle cx="176" cy="-54.48" r="2" fill="#95acff"/>
<circle cx="177" cy="-37.8" r="2" fill="#95acff"/>
<circle cx="178" cy="-65.59" r="2" fill="#95acff"/>
<circle cx="179" cy="-38.42" r="2" fill="#95acff"/>
<circle cx="180" cy="-11.24" r="2" fill="#95acff"/>
<circle cx="181" cy="-49.54" r="2" fill="#95acff"/>
<circle cx="182" cy="-22.36" r="2" fill="#95acff"/>
<circle cx="183" cy="-60.65" r="2" fill="#95acff"/>
<circle cx="184" cy="-33.48" r="2" fill="#95acff"/>
<circle cx="185" cy="-6.3" r="2" fill="#95acff"/>
<circle cx="186" cy="-44.59" r="2" fill="#95acff"/>
<circle cx="187" cy="-17.42" r="2" fill="#95acff"/>
<circle cx="188" cy="-55.71" r="2" fill="#95acff"/>
<circle cx="189" cy="-28.54" r="2" fill="#95acff"/>
<circle cx="190" cy="-66.83" r="2" fill="#95acff"/>
<circle cx="191" cy="-39.65" r="2" fill="#95acff"/>
<circle cx="192" cy="-12.48" r="2" fill="#95acff"/>
<circle cx="193" cy="-50.77" r="2" fill="#95acff"/>
<circle cx="194" cy="-23.59" r="2" fill="#95acff"/>
<circle cx="195" cy="-61.89" r="2" fill="#95acff"/>
<circle cx="196" cy="-34.71" r="2" fill="#95acff"/>
<circle cx="197" cy="-7.54" r="2" fill="#95acff"/>
<circle cx="198" cy="-45.83" r="2" fill="#95acff"/>
<circle cx="199" cy="-18.65" r="2" fill="#95acff"/>
<circle cx="200" cy="-56.95" r="2" fill="#95acff"/>
<circle cx="201" cy="-29.77" r="2" fill="#95acff"/>
<circle cx="202" cy="-68.06" r="2" fill="#95acff"/>
<circle cx="203" cy="-40.89" r="2" fill="#95acff"/>
<circle cx="204" cy="-13.71" r="2" fill="#95acff"/>
<circle cx="205" cy="-52.01" r="2" fill="#95acff"/>
<circle cx="206" cy="-24.83" r="2" fill="#95acff"/>
<circle cx="207" cy="-63.12" r="2" fill="#95acff"/>
<circle cx="208" cy="-35.95" r="2" fill="#95acff"/>
<circle cx="209" cy="-8.77" r="2" fill="#95acff"/>
<circle cx="210" cy="-47.06" r="2" fill="#95acff"/>
<circle cx="211" cy="-19.89" r="2" fill="#95acff"/>
<circle cx="212" cy="-58.18" r="2" fill="#95acff"/>
<circle cx="213" cy="-31.01" r="2" fill="#95acff"/>
<circle cx="214" cy="-69.3" r="2" fill="#95acff"/>
<circle cx="215" cy="-42.12" r="2" fill="#95acff"/>
<circle cx="216" cy="-14.95" r="2" fill="#95acff"/>
<circle cx="217" cy="-53.24" r="2" fill="#95acff"/>
<circle cx="218" cy="-26.06" r="2" fill="#95acff"/>
<circle cx="219" cy="-64.36" r="2" fill="#95acff"/>
<circle cx="220" cy="-37.18" r="2" fill="#95acff"/>
<circle cx="221" cy="-10.01" r="2" fill="#95acff"/>
<circle cx="234" cy="-6.3" r="2" fill="#68d2bb"/>
<circle cx="235" cy="-44.59" r="2" fill="#68d2bb"/>
<circle cx="236" cy="-17.42" r="2" fill="#68d2bb"/>
<circle cx="237" cy="-55.71" r="2" fill="#68d2bb"/>
<circle cx="238" cy="-28.54" r="2" fill="#68d2bb"/>
<circle cx="239" cy="-66.83" r="2" fill="#68d2bb"/>
<circle cx="240" cy="-39.65" r="2" fill="#68d2bb"/>
<circle cx="241" cy="-12.48" r="2" fill="#68d2bb"/>
<circle cx="242" cy="-50.77" r="2" fill="#68d2bb"/>
<circle cx="243" cy="-23.59" r="2" fill="#68d2bb"/>
<circle cx="244" cy="-61.89" r="2" fill="#68d2bb"/>
<circle cx="245" cy="-34.71" r="2" fill="#68d2bb"/>
<circle cx="246" cy="-7.54" r="2" fill="#68d2bb"/>
<circle cx="247" cy="-45.83" r="2" fill="#68d2bb"/>
<circle cx="248" cy="-18.65" r="2" fill="#68d2bb"/>
<circle cx="249" cy="-56.95" r="2" fill="#68d2bb"/>
<circle cx="250" cy="-29.77" r="2" fill="#68d2bb"/>
<circle cx="251" cy="-68.06" r="2" fill="#68d2bb"/>
<circle cx="252" cy="-40.89" r="2" fill="#68d2bb"/>
<circle cx="253" cy="-13.71" r="2" fill="#68d2bb"/>
<circle cx="254" cy="-52.01" r="2" fill="#68d2bb"/>
<circle cx="255" cy="-24.83" r="2" fill="#68d2bb"/>
<circle cx="256" cy="-63.12" r="2" fill="#68d2bb"/>
<circle cx="257" cy="-35.95" r="2" fill="#68d2bb"/>
<circle cx="258" cy="-8.77" r="2" fill="#68d2bb"/>
<circle cx="259" cy="-47.06" r="2" fill="#68d2bb"/>
<circle cx="260" cy="-19.89" r="2" fill="#68d2bb"/>
<circle cx="261" cy="-58.18" r="2" fill="#68d2bb"/>
<circle cx="262" cy="-31.01" r="2" fill="#68d2bb"/>
<circle cx="263" cy="-69.3" r="2" fill="#68d2bb"/>
<circle cx="264" cy="-42.12" r="2" fill="#68d2bb"/>
<circle cx="265" cy="-14.95" r="2" fill="#68d2bb"/>
<circle cx="266" cy="-53.24" r="2" fill="#68d2bb"/>
<circle cx="267" cy="-26.06" r="2" fill="#68d2bb"/>
<circle cx="268" cy="-64.36" r="2" fill="#68d2bb"/>
<circle cx="269" cy="-37.18" r="2" fill="#68d2bb"/>
<circle cx="270" cy="-10.01" r="2" fill="#68d2bb"/>
<circle cx="271" cy="-48.3" r="2" fill="#68d2bb"/>
<circle cx="272" cy="-21.12" r="2" fill="#68d2bb"/>
<circle cx="273" cy="-59.42" r="2" fill="#68d2bb"/>
<circle cx="274" cy="-32.24" r="2" fill="#68d2bb"/>
<circle cx="275" cy="-70.54" r="2" fill="#68d2bb"/>
<circle cx="276" cy="-43.36" r="2" fill="#68d2bb"/>
<circle cx="277" cy="-16.18" r="2" fill="#68d2bb"/>
<circle cx="278" cy="-54.48" r="2" fill="#68d2bb"/>
<circle cx="279" cy="-27.3" r="2" fill="#68d2bb"/>
<circle cx="280" cy="-65.59" r="2" fill="#68d2bb"/>
<circle cx="281" cy="-38.42" r="2" fill="#68d2bb"/>
<circle cx="282" cy="-11.24" r="2" fill="#68d2bb"/>
<circle cx="283" cy="-49.54" r="2" fill="#68d2bb"/>
<circle cx="284" cy="-22.36" r="2" fill="#68d2bb"/>
<circle cx="285" cy="-60.65" r="2" fill="#68d2bb"/>
<circle cx="286" cy="-33.48" r="2" fill="#68d2bb"/>
<circle cx="287" cy="-6.3" r="2" fill="#68d2bb"/>
<circle cx="288" cy="-44.59" r="2" fill="#68d2bb"/>
<circle cx="289" cy="-17.42" r="2" fill="#68d2bb"/>
<circle cx="290" cy="-55.71" r="2" fill="#68d2bb"/>
<circle cx="291" cy="-28.54" r="2" fill="#68d2bb"/>
<circle cx="292" cy="-66.83" r="2" fill="#68d2bb"/>
<circle cx="293" cy="-39.65" r="2" fill="#68d2bb"/>
<circle cx="294" cy="-12.48" r="2" fill="#68d2bb"/>
<circle cx="295" cy="-50.77" r="2" fill="#68d2bb"/>
<circle cx="296" cy="-23.59" r="2" fill="#68d2bb"/>
<circle cx="297" cy="-61.89" r="2" fill="#68d2bb"/>
<circle cx="298" cy="-34.71" r="2" fill="#68d2bb"/>
<circle cx="299" cy="-7.54" r="2" fill="#68d2bb"/>
<circle cx="300" cy="-45.83" r="2" fill="#68d2bb"/>
<circle cx="301" cy="-18.65" r="2" fill="#68d2bb"/>
<circle cx="302" cy="-56.95" r="2" fill="#68d2bb"/>
<circle cx="303" cy="-29.77" r="2" fill="#68d2bb"/>
<circle cx="304" cy="-68.06" r="2" fill="#68d2bb"/>
<circle cx="305" cy="-40.89" r="2" fill="#68d2bb"/>
<circle cx="306" cy="-13.71" r="2" fill="#68d2bb"/>
<circle cx="307" cy="-52.01" r="2" fill="#68d2bb"/>
<circle cx="308" cy="-24.83" r="2" fill="#68d2bb"/>
<circle cx="309" cy="-63.12" r="2" fill="#68d2bb"/>
<circle cx="310" cy="-35.95" r="2" fill="#68d2bb"/>
<circle cx="311" cy="-8.77" r="2" fill="#68d2bb"/>
<circle cx="312" cy="-47.06" r="2" fill="#68d2bb"/>
<circle cx="313" cy="-19.89" r="2" fill="#68d2bb"/>
<circle cx="314" cy="-58.18" r="2" fill="#68d2bb"/>
<circle cx="315" cy="-31.01" r="2" fill="#68d2bb"/>
<circle cx="316" cy="-69.3" r="2" fill="#68d2bb"/>
<circle cx="317" cy="-42.12" r="2" fill="#68d2bb"/>
<circle cx="318" cy="-14.95" r="2" fill="#68d2bb"/>
<circle cx="319" cy="-53.24" r="2" fill="#68d2bb"/>
<circle cx="320" cy="-26.06" r="2" fill="#68d2bb"/>
<circle cx="321" cy="-64.36" r="2" fill="#68d2bb"/>
<circle cx="322" cy="-37.18" r="2" fill="#68d2bb"/>
<circle cx="323" cy="-10.01" r="2" fill="#68d2bb"/>
<circle cx="324" cy="-48.3" r="2" fill="#68d2bb"/>
<circle cx="325" cy="-21.12" r="2" fill="#68d2bb"/>
<circle cx="326" cy="-59.42" r="2" fill="#68d2bb"/>
<circle cx="327" cy="-32.24" r="2" fill="#68d2bb"/>
<circle cx="328" cy="-70.54" r="2" fill="#68d2bb"/>
<circle cx="329" cy="-43.36" r="2" fill="#68d2bb"/>
<circle cx="330" cy="-16.18" r="2" fill="#68d2bb"/>
<circle cx="331" cy="-54.48" r="2" fill="#68d2bb"/>
<circle cx="332" cy="-27.3" r="2" fill="#68d2bb"/>
<circle cx="333" cy="-65.59" r="2" fill="#68d2bb"/>
<circle cx="334" cy="-38.42" r="2" fill="#68d2bb"/>
<circle cx="335" cy="-11.24" r="2" fill="#68d2bb"/>
<circle cx="336" cy="-49.54" r="2" fill="#68d2bb"/>
<circle cx="337" cy="-22.36" r="2" fill="#68d2bb"/>
<circle cx="338" cy="-60.65" r="2" fill="#68d2bb"/>
<circle cx="351" cy="-6.3" r="2" fill="#95acff"/>
<circle cx="352" cy="-44.59" r="2" fill="#95acff"/>
<circle cx="353" cy="-17.42" r="2" fill="#95acff"/>
<circle cx="354" cy="-55.71" r="2" fill="#95acff"/>
<circle cx="355" cy="-28.54" r="2" fill="#95acff"/>
<circle cx="356" cy="-66.83" r="2" fill="#95acff"/>
<circle cx="357" cy="-39.65" r="2" fill="#95acff"/>
<circle cx="358" cy="-12.48" r="2" fill="#95acff"/>
<circle cx="359" cy="-50.77" r="2" fill="#95acff"/>
<circle cx="360" cy="-23.59" r="2" fill="#95acff"/>
<circle cx="361" cy="-61.89" r="2" fill="#95acff"/>
<circle cx="362" cy="-34.71" r="2" fill="#95acff"/>
<circle cx="363" cy="-7.54" r="2" fill="#95acff"/>
<circle cx="364" cy="-45.83" r="2" fill="#95acff"/>
<circle cx="365" cy="-18.65" r="2" fill="#95acff"/>
<circle cx="366" cy="-56.95" r="2" fill="#95acff"/>
<circle cx="367" cy="-29.77" r="2" fill="#95acff"/>
<circle cx="368" cy="-68.06" r="2" fill="#95acff"/>
<circle cx="369" cy="-40.89" r="2" fill="#95acff"/>
<circle cx="370" cy="-13.71" r="2" fill="#95acff"/>
<circle cx="371" cy="-52.01" r="2" fill="#95acff"/>
<circle cx="372" cy="-24.83" r="2" fill="#95acff"/>
<circle cx="373" cy="-63.12" r="2" fill="#95acff"/>
<circle cx="374" cy="-35.95" r="2" fill="#95acff"/>
<circle cx="375" cy="-8.77" r="2" fill="#95acff"/>
<circle cx="376" cy="-47.06" r="2" fill="#95acff"/>
<circle cx="377" cy="-19.89" r="2" fill="#95acff"/>
<circle cx="378" cy="-58.18" r="2" fill="#95acff"/>
<circle cx="379" cy="-31.01" r="2" fill="#95acff"/>
<circle cx="380" cy="-69.3" r="2" fill="#95acff"/>
<circle cx="381" cy="-42.12" r="2" fill="#95acff"/>
<circle cx="382" cy="-14.95" r="2" fill="#95acff"/>
<circle cx="383" cy="-53.24" r="2" fill="#95acff"/>
<circle cx="384" cy="-26.06" r="2" fill="#95acff"/>
<circle cx="385" cy="-64.36" r="2" fill="#95acff"/>
<circle cx="386" cy="-37.18" r="2" fill="#95acff"/>
<circle cx="387" cy="-10.01" r="2" fill="#95acff"/>
<circle cx="388" cy="-48.3" r="2" fill="#95acff"/>
<circle cx="389" cy="-21.12" r="2" fill="#95acff"/>
<circle cx="390" cy="-59.42" r="2" fill="#95acff"/>
<circle cx="391" cy="-32.24" r="2" fill="#95acff"/>
<circle cx="392" cy="-70.54" r="2" fill="#95acff"/>
<circle cx="393" cy="-50.4" r="2" fill="#95acff"/>
<circle cx="394" cy="-63" r="2" fill="#95acff"/>
<circle cx="395" cy="-75.6" r="2" fill="#95acff"/>
<circle cx="396" cy="-88.2" r="2" fill="#95acff"/>
<circle cx="397" cy="-100.8" r="2" fill="#95acff"/>
<circle cx="398" cy="-113.4" r="2" fill="#95acff"/>
<circle cx="399" cy="-126" r="2" fill="#95acff"/>
<circle cx="400" cy="-113.4" r="2" fill="#95acff"/>
<circle cx="401" cy="-100.8" r="2" fill="#95acff"/>
<circle cx="402" cy="-88.2" r="2" fill="#95acff"/>
<circle cx="403" cy="-75.6" r="2" fill="#95acff"/>
<circle cx="404" cy="-63" r="2" fill="#95acff"/>
<circle cx="405" cy="-50.4" r="2" fill="#95acff"/>
<circle cx="406" cy="-37.8" r="2" fill="#95acff"/>
<circle cx="407" cy="-55.71" r="2" fill="#95acff"/>
<circle cx="408" cy="-28.54" r="2" fill="#95acff"/>
<circle cx="409" cy="-66.83" r="2" fill="#95acff"/>
<circle cx="410" cy="-39.65" r="2" fill="#95acff"/>
<circle cx="411" cy="-12.48" r="2" fill="#95acff"/>
<circle cx="412" cy="-50.77" r="2" fill="#95acff"/>
<circle cx="413" cy="-23.59" r="2" fill="#95acff"/>
<circle cx="414" cy="-61.89" r="2" fill="#95acff"/>
<circle cx="415" cy="-34.71" r="2" fill="#95acff"/>
<circle cx="416" cy="-7.54" r="2" fill="#95acff"/>
<circle cx="417" cy="-45.83" r="2" fill="#95acff"/>
<circle cx="418" cy="-18.65" r="2" fill="#95acff"/>
<circle cx="419" cy="-56.95" r="2" fill="#95acff"/>
<circle cx="420" cy="-29.77" r="2" fill="#95acff"/>
<circle cx="421" cy="-68.06" r="2" fill="#95acff"/>
<circle cx="422" cy="-40.89" r="2" fill="#95acff"/>
<circle cx="423" cy="-13.71" r="2" fill="#95acff"/>
<circle cx="424" cy="-52.01" r="2" fill="#95acff"/>
<circle cx="425" cy="-24.83" r="2" fill="#95acff"/>
</svg>
<!-- /fig -->
