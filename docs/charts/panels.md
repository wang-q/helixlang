# 分面与组图

[分面函数](../INTEGRATIONS.md#分面与共用图例)用两角规定各图的绘图区。把同一批行画两次用 `@plot:facet:grid`，按某一列的值拆行用 `@plot:facet:wrap`。前两幅图改绘自 Hadley Wickham 的《A Layered Grammar of Graphics》图 10 和图 16。接着用四组模拟观测和六地的大麦试验检查分组、坐标范围和图例。
[刻度长短不一](#给刻度文字留出列间距)时，也可以先量完各图再排版。

## 一千颗钻石的两种尺度

[钻石表](heatmap/diamonds.tsv)的前 1,000 行同时参加两图。论文第 14 页说明样本量，第 15 页给出图 10。原文未列出行号，本例固定用表中的次序。左图按克拉和美元等距排刻度，右图中 0.25 到 0.5 克拉的间距和 1 到 2 克拉相同。

右图先对克拉数和价格分别取十进制对数，再[拟合直线](regression.md)。截距约 3.668146，斜率约 1.661694。两端的预测值还原成美元后约为 405 和 40,041。最大实测价格为 18,120 美元，右图的纵轴还要容纳拟合线的右端。两根对数轴的[刻度](../spec/chart.md#范围与刻度)都接收原值。

<!-- data heatmap/diamonds -->
```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(900,420,16) as @t;
page @t:page;
draw @t:background;
@plot:facet:grid([90,75],[860,350],2,2,[110,0]) as [@a,@b];
take(@diamonds,1000) as @rows;
map(@rows,r=>@r:carat) as @x;
map(@rows,r=>@r:price) as @y;
@plot:stat:linear(map(@x,v=>log10(@v)),map(@y,v=>log10(@v))) as @m;
[min(@x),max(@x)] as @ends;
map(@ends,v=>pow(10,@m:intercept+@m:slope*log10(@v))) as @fit;
options(data=@rows,x="carat",y="price",r=2.4,fill=alpha(@t:accent,0.55)) as @points;
options(title="Weight (ct)",grid=true) as @weight;
options(title="Price (USD)",grid=true) as @price;
draw text([90,385],"A    Linear scales",anchor="west",style=@t:heading);
draw chart(@a:a,@a:b,style=@t:chart,
    x_axis=@weight | with(min=0,max=4,ticks=[0,1,2,3,4]),
    y_axis=@price | with(min=0,max=20000,ticks=options(step=5000)))
    | scatter(@points);
draw text([530,385],"B    Log scales and log-log fit",anchor="west",style=@t:heading);
draw chart(@b:a,@b:b,style=@t:chart,
    x_axis=@weight | with(logarithmic=true,min=0.2,max=4,ticks=[0.25,0.5,1,2,4]),
    y_axis=@price | with(logarithmic=true,min=300,max=50000,ticks=[500,1000,2000,5000,10000,20000,50000]))
    | scatter(@points)
    | line(x=@ends,y=@fit,style=@t:line,stroke=@t:warm);
```

<!-- fig diamond-price -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -420 900 420" width="900" height="420">
<rect x="0" y="-420" width="900" height="420" rx="0" fill="#ffffff"/>
<text x="90" y="-376.35" textLength="159.7" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">A    Linear scales</text>
<path d="M 90 -75 L 90 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="90" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">0</text>
<path d="M 172.5 -75 L 172.5 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 172.5 -75 L 172.5 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="172.5" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">1</text>
<path d="M 255 -75 L 255 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 255 -75 L 255 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="255" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">2</text>
<path d="M 337.5 -75 L 337.5 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 337.5 -75 L 337.5 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="337.5" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">3</text>
<path d="M 420 -75 L 420 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 420 -75 L 420 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="420" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">4</text>
<path d="M 90 -75 L 420 -75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="255" y="-19.59" textLength="84.9" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">Weight (ct)</text>
<path d="M 90 -75 L 85 -75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="81" y="-68.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">0</text>
<path d="M 90 -143.75 L 420 -143.75" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 90 -143.75 L 85 -143.75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="81" y="-136.83" textLength="34.72" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">5000</text>
<path d="M 90 -212.5 L 420 -212.5" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 90 -212.5 L 85 -212.5" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="81" y="-205.58" textLength="42.26" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">10000</text>
<path d="M 90 -281.25 L 420 -281.25" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 90 -281.25 L 85 -281.25" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="81" y="-274.33" textLength="42.29" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">15000</text>
<path d="M 90 -350 L 420 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 90 -350 L 85 -350" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="81" y="-343.08" textLength="43.39" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">20000</text>
<path d="M 90 -75 L 90 -350" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="21.11" y="-205.58" transform="rotate(-90 21.11 -212.5)" textLength="88.42" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">Price (USD)</text>
<circle cx="201.38" cy="-155.6" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.32" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-105.91" r="2.4" fill="#006d778c"/>
<circle cx="111.45" cy="-82.97" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-85.34" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-294.44" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-87.62" r="2.4" fill="#006d778c"/>
<circle cx="275.62" cy="-310.72" r="2.4" fill="#006d778c"/>
<circle cx="110.62" cy="-85.18" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-118.19" r="2.4" fill="#006d778c"/>
<circle cx="255.82" cy="-273.36" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-166.97" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-118.89" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-130.88" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-97.4" r="2.4" fill="#006d778c"/>
<circle cx="193.95" cy="-197.94" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-88.97" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-80.76" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-121.17" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-99.12" r="2.4" fill="#006d778c"/>
<circle cx="257.47" cy="-239.56" r="2.4" fill="#006d778c"/>
<circle cx="206.32" cy="-171.09" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-79.85" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-214.75" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-82.59" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-96.78" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-90.57" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-143.75" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-82.29" r="2.4" fill="#006d778c"/>
<circle cx="110.62" cy="-82.91" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.15" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-139.18" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-99.45" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-82.21" r="2.4" fill="#006d778c"/>
<circle cx="219.53" cy="-218.65" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-120.79" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-131.62" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-129.27" r="2.4" fill="#006d778c"/>
<circle cx="178.27" cy="-137.19" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-88.15" r="2.4" fill="#006d778c"/>
<circle cx="152.7" cy="-126.32" r="2.4" fill="#006d778c"/>
<circle cx="156" cy="-109.77" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-99.31" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-87.66" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-272.46" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-118.66" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-228.49" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-89.95" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.96" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-237.48" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-100.37" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-87.47" r="2.4" fill="#006d778c"/>
<circle cx="140.32" cy="-93.97" r="2.4" fill="#006d778c"/>
<circle cx="220.35" cy="-160.17" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-84.45" r="2.4" fill="#006d778c"/>
<circle cx="194.77" cy="-199.93" r="2.4" fill="#006d778c"/>
<circle cx="160.12" cy="-107.62" r="2.4" fill="#006d778c"/>
<circle cx="269.85" cy="-320.31" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-115.14" r="2.4" fill="#006d778c"/>
<circle cx="189" cy="-176.35" r="2.4" fill="#006d778c"/>
<circle cx="153.52" cy="-114.13" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-100.31" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-154.41" r="2.4" fill="#006d778c"/>
<circle cx="198.07" cy="-193.02" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-112.79" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-102.09" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-102.84" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-92.59" r="2.4" fill="#006d778c"/>
<circle cx="230.25" cy="-273.62" r="2.4" fill="#006d778c"/>
<circle cx="223.65" cy="-232.12" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-193.47" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-118.11" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-83.68" r="2.4" fill="#006d778c"/>
<circle cx="180.75" cy="-155.96" r="2.4" fill="#006d778c"/>
<circle cx="183.23" cy="-142.68" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-81.57" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-135.88" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-118.72" r="2.4" fill="#006d778c"/>
<circle cx="216.23" cy="-210.07" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-137.1" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-112.73" r="2.4" fill="#006d778c"/>
<circle cx="296.25" cy="-274.4" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.59" r="2.4" fill="#006d778c"/>
<circle cx="259.95" cy="-303.29" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-88.97" r="2.4" fill="#006d778c"/>
<circle cx="197.25" cy="-168.58" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-87.25" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.76" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-119.23" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-108" r="2.4" fill="#006d778c"/>
<circle cx="193.12" cy="-168.27" r="2.4" fill="#006d778c"/>
<circle cx="234.38" cy="-180.11" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-146.61" r="2.4" fill="#006d778c"/>
<circle cx="120.53" cy="-86.87" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-117.58" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-89.79" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-85.71" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-115.52" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-87.53" r="2.4" fill="#006d778c"/>
<circle cx="182.4" cy="-173.24" r="2.4" fill="#006d778c"/>
<circle cx="157.65" cy="-109.36" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-147.33" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-85.22" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-174.63" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-111.07" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-206.08" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-123.46" r="2.4" fill="#006d778c"/>
<circle cx="186.52" cy="-142.57" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-88.5" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-81.24" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-129.34" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-82.96" r="2.4" fill="#006d778c"/>
<circle cx="169.2" cy="-130.81" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-140.97" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-115.18" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-90.22" r="2.4" fill="#006d778c"/>
<circle cx="136.2" cy="-92.7" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-98.87" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-91.32" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-82.99" r="2.4" fill="#006d778c"/>
<circle cx="186.52" cy="-198.02" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-92.81" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-113.8" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-128.67" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.05" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-115.67" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-81.39" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-132.1" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-128.2" r="2.4" fill="#006d778c"/>
<circle cx="218.7" cy="-215.39" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-87.11" r="2.4" fill="#006d778c"/>
<circle cx="156.82" cy="-121.13" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-90.15" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-84.85" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-84.54" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-92.02" r="2.4" fill="#006d778c"/>
<circle cx="139.5" cy="-101.44" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-88.93" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-229.08" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-153.94" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-98.13" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-81.37" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-85.52" r="2.4" fill="#006d778c"/>
<circle cx="191.48" cy="-125.76" r="2.4" fill="#006d778c"/>
<circle cx="152.7" cy="-117.13" r="2.4" fill="#006d778c"/>
<circle cx="165.9" cy="-120.99" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-175.94" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-81.86" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-86.45" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-109.17" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.15" r="2.4" fill="#006d778c"/>
<circle cx="151.05" cy="-108.14" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-85.52" r="2.4" fill="#006d778c"/>
<circle cx="216.23" cy="-204.58" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-222.57" r="2.4" fill="#006d778c"/>
<circle cx="180.75" cy="-174.99" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-176.58" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-140.51" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-84.39" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-126.75" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-88.68" r="2.4" fill="#006d778c"/>
<circle cx="152.7" cy="-114.02" r="2.4" fill="#006d778c"/>
<circle cx="111.45" cy="-83.21" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-105.46" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-92.05" r="2.4" fill="#006d778c"/>
<circle cx="184.05" cy="-126.36" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-100.77" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-110.38" r="2.4" fill="#006d778c"/>
<circle cx="156.82" cy="-122.86" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-83.65" r="2.4" fill="#006d778c"/>
<circle cx="118.88" cy="-84.2" r="2.4" fill="#006d778c"/>
<circle cx="257.47" cy="-324.08" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-85.07" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-85.86" r="2.4" fill="#006d778c"/>
<circle cx="219.53" cy="-193.18" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-106.71" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-84.62" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-187.42" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-165.09" r="2.4" fill="#006d778c"/>
<circle cx="137.85" cy="-91.95" r="2.4" fill="#006d778c"/>
<circle cx="226.95" cy="-214.34" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-88.31" r="2.4" fill="#006d778c"/>
<circle cx="257.47" cy="-319.09" r="2.4" fill="#006d778c"/>
<circle cx="243.45" cy="-209.63" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-100.4" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-81.43" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-84.17" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-92.19" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-88.05" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-125.39" r="2.4" fill="#006d778c"/>
<circle cx="208.8" cy="-145.96" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-132.35" r="2.4" fill="#006d778c"/>
<circle cx="231.07" cy="-212.14" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-106.5" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-82.71" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-156.66" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-121.81" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-86.89" r="2.4" fill="#006d778c"/>
<circle cx="262.42" cy="-266.58" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-87.54" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-89.84" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-162.55" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-90.85" r="2.4" fill="#006d778c"/>
<circle cx="185.7" cy="-136.26" r="2.4" fill="#006d778c"/>
<circle cx="165.9" cy="-128.25" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-109.58" r="2.4" fill="#006d778c"/>
<circle cx="181.58" cy="-170.73" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-108.55" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-82.89" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-149.11" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-87.04" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-124.56" r="2.4" fill="#006d778c"/>
<circle cx="192.3" cy="-149.84" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-86.92" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-86.55" r="2.4" fill="#006d778c"/>
<circle cx="198.07" cy="-178.5" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-111.89" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-98.03" r="2.4" fill="#006d778c"/>
<circle cx="120.53" cy="-81.45" r="2.4" fill="#006d778c"/>
<circle cx="165.9" cy="-134.47" r="2.4" fill="#006d778c"/>
<circle cx="230.25" cy="-229.78" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-86.91" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-130.07" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-84.16" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-93.38" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-86.66" r="2.4" fill="#006d778c"/>
<circle cx="139.5" cy="-104.04" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-106.01" r="2.4" fill="#006d778c"/>
<circle cx="113.1" cy="-83.88" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-100.45" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-89.09" r="2.4" fill="#006d778c"/>
<circle cx="193.95" cy="-140.2" r="2.4" fill="#006d778c"/>
<circle cx="111.45" cy="-83.25" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-222.01" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-85.52" r="2.4" fill="#006d778c"/>
<circle cx="120.53" cy="-86.45" r="2.4" fill="#006d778c"/>
<circle cx="122.18" cy="-90.36" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-130.92" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-118.94" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-82.59" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-131.31" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-113.05" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-108.12" r="2.4" fill="#006d778c"/>
<circle cx="189" cy="-155.38" r="2.4" fill="#006d778c"/>
<circle cx="127.12" cy="-86.34" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-139.46" r="2.4" fill="#006d778c"/>
<circle cx="158.48" cy="-113.36" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-86.14" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-85.37" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-200.37" r="2.4" fill="#006d778c"/>
<circle cx="230.25" cy="-289.06" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-119.54" r="2.4" fill="#006d778c"/>
<circle cx="120.53" cy="-89.31" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-89.95" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-166.12" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-175.51" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-102.22" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-130.3" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-117.79" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-87.86" r="2.4" fill="#006d778c"/>
<circle cx="137.02" cy="-110.92" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.5" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-101.68" r="2.4" fill="#006d778c"/>
<circle cx="113.1" cy="-83.88" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-89.27" r="2.4" fill="#006d778c"/>
<circle cx="259.12" cy="-312.79" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.6" r="2.4" fill="#006d778c"/>
<circle cx="257.47" cy="-324.15" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-189.36" r="2.4" fill="#006d778c"/>
<circle cx="202.2" cy="-198.43" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.59" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-82.59" r="2.4" fill="#006d778c"/>
<circle cx="282.22" cy="-277.28" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-117.57" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-83.25" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-188.29" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-85.85" r="2.4" fill="#006d778c"/>
<circle cx="255.82" cy="-305.7" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-86.7" r="2.4" fill="#006d778c"/>
<circle cx="193.95" cy="-157.47" r="2.4" fill="#006d778c"/>
<circle cx="142.8" cy="-113.32" r="2.4" fill="#006d778c"/>
<circle cx="137.85" cy="-126.44" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-81.76" r="2.4" fill="#006d778c"/>
<circle cx="255" cy="-287.45" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-174.78" r="2.4" fill="#006d778c"/>
<circle cx="189" cy="-190.99" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-88.79" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-127.14" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-163.56" r="2.4" fill="#006d778c"/>
<circle cx="199.73" cy="-168.38" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-124.69" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-101.35" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-86.98" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-83.19" r="2.4" fill="#006d778c"/>
<circle cx="267.38" cy="-274.84" r="2.4" fill="#006d778c"/>
<circle cx="194.77" cy="-147.67" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-128.12" r="2.4" fill="#006d778c"/>
<circle cx="176.62" cy="-138.06" r="2.4" fill="#006d778c"/>
<circle cx="207.98" cy="-193.24" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-108.69" r="2.4" fill="#006d778c"/>
<circle cx="142.8" cy="-110.57" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-85.92" r="2.4" fill="#006d778c"/>
<circle cx="130.43" cy="-91.36" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-100.4" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-81.74" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-83.61" r="2.4" fill="#006d778c"/>
<circle cx="189" cy="-175.13" r="2.4" fill="#006d778c"/>
<circle cx="198.07" cy="-153.98" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-84.62" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-94.43" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-88.78" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.28" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-100.99" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-90.92" r="2.4" fill="#006d778c"/>
<circle cx="180.75" cy="-170.86" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-276.49" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-112.48" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-152.37" r="2.4" fill="#006d778c"/>
<circle cx="194.77" cy="-153.24" r="2.4" fill="#006d778c"/>
<circle cx="182.4" cy="-144" r="2.4" fill="#006d778c"/>
<circle cx="160.95" cy="-112.91" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-90.33" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-85.34" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-145.87" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-83.15" r="2.4" fill="#006d778c"/>
<circle cx="137.85" cy="-99.17" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-81.94" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-82.19" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.13" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-82.71" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-106.18" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-89.84" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-106.89" r="2.4" fill="#006d778c"/>
<circle cx="193.95" cy="-212.77" r="2.4" fill="#006d778c"/>
<circle cx="156" cy="-111.07" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-81.57" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-90.69" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-84.9" r="2.4" fill="#006d778c"/>
<circle cx="146.93" cy="-100.05" r="2.4" fill="#006d778c"/>
<circle cx="126.3" cy="-88.61" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-118.99" r="2.4" fill="#006d778c"/>
<circle cx="217.88" cy="-183.78" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-156.39" r="2.4" fill="#006d778c"/>
<circle cx="223.65" cy="-251.38" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-114.75" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.87" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-93.59" r="2.4" fill="#006d778c"/>
<circle cx="220.35" cy="-197.87" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-109.53" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-107.5" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-84.47" r="2.4" fill="#006d778c"/>
<circle cx="198.07" cy="-190.9" r="2.4" fill="#006d778c"/>
<circle cx="255.82" cy="-293.86" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-86.37" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-140" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-189.92" r="2.4" fill="#006d778c"/>
<circle cx="113.93" cy="-81.57" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-167.23" r="2.4" fill="#006d778c"/>
<circle cx="192.3" cy="-160.99" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.4" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-97.89" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-188.95" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-115.33" r="2.4" fill="#006d778c"/>
<circle cx="217.88" cy="-172.16" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-206.16" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-123.59" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-84.85" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-83.47" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-96.68" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-140.44" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-97.4" r="2.4" fill="#006d778c"/>
<circle cx="136.2" cy="-119.96" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-116.15" r="2.4" fill="#006d778c"/>
<circle cx="112.28" cy="-84.53" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-88.65" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-135.49" r="2.4" fill="#006d778c"/>
<circle cx="191.48" cy="-212.49" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-132.13" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-85.53" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-85.13" r="2.4" fill="#006d778c"/>
<circle cx="137.85" cy="-102.02" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-86.58" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-97.1" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-142.1" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-104.16" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.64" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-80.67" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-167.32" r="2.4" fill="#006d778c"/>
<circle cx="183.23" cy="-153.76" r="2.4" fill="#006d778c"/>
<circle cx="137.85" cy="-102.16" r="2.4" fill="#006d778c"/>
<circle cx="155.18" cy="-108.73" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-99.86" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-90.47" r="2.4" fill="#006d778c"/>
<circle cx="151.05" cy="-122.22" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-88.68" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-98.87" r="2.4" fill="#006d778c"/>
<circle cx="192.3" cy="-197.2" r="2.4" fill="#006d778c"/>
<circle cx="137.02" cy="-99.97" r="2.4" fill="#006d778c"/>
<circle cx="166.73" cy="-119.69" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-91.17" r="2.4" fill="#006d778c"/>
<circle cx="112.28" cy="-80.94" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-152.63" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-82.66" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-86.71" r="2.4" fill="#006d778c"/>
<circle cx="136.2" cy="-101.26" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-85.42" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-114.32" r="2.4" fill="#006d778c"/>
<circle cx="178.27" cy="-170.11" r="2.4" fill="#006d778c"/>
<circle cx="273.15" cy="-300.47" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.75" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-85.53" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-141.07" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-188.64" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-96.52" r="2.4" fill="#006d778c"/>
<circle cx="175.8" cy="-159.58" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.44" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-229.19" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-87.65" r="2.4" fill="#006d778c"/>
<circle cx="223.65" cy="-278.86" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-88.21" r="2.4" fill="#006d778c"/>
<circle cx="202.2" cy="-225.27" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-135.54" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-85.26" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-144.9" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-124.24" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-82.71" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-121.9" r="2.4" fill="#006d778c"/>
<circle cx="113.1" cy="-83.64" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.53" r="2.4" fill="#006d778c"/>
<circle cx="257.47" cy="-285.68" r="2.4" fill="#006d778c"/>
<circle cx="178.27" cy="-143.05" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-277.94" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-82.33" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-82.85" r="2.4" fill="#006d778c"/>
<circle cx="118.88" cy="-89.08" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.28" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-80.79" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-84.69" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-96.88" r="2.4" fill="#006d778c"/>
<circle cx="193.95" cy="-225.18" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-87.61" r="2.4" fill="#006d778c"/>
<circle cx="138.68" cy="-109.29" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-83.36" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-108.32" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.55" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-155.51" r="2.4" fill="#006d778c"/>
<circle cx="118.88" cy="-86.4" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-89.59" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-161.17" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-154.48" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-81.93" r="2.4" fill="#006d778c"/>
<circle cx="160.12" cy="-115.05" r="2.4" fill="#006d778c"/>
<circle cx="198.07" cy="-162.56" r="2.4" fill="#006d778c"/>
<circle cx="391.12" cy="-235.43" r="2.4" fill="#006d778c"/>
<circle cx="111.45" cy="-82.49" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-86.1" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-138.25" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-84.16" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-87.87" r="2.4" fill="#006d778c"/>
<circle cx="189" cy="-204.58" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-111.53" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-190.72" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-104.82" r="2.4" fill="#006d778c"/>
<circle cx="182.4" cy="-148.74" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-98.03" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-172.02" r="2.4" fill="#006d778c"/>
<circle cx="136.2" cy="-106.36" r="2.4" fill="#006d778c"/>
<circle cx="184.05" cy="-146.89" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.79" r="2.4" fill="#006d778c"/>
<circle cx="137.02" cy="-90.12" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.88" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.04" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-160.54" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-110.52" r="2.4" fill="#006d778c"/>
<circle cx="138.68" cy="-92.04" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-225.15" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-150.76" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-132.75" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-184.41" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-142.66" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-97.73" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-88.85" r="2.4" fill="#006d778c"/>
<circle cx="120.53" cy="-99.26" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-84.32" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-133.22" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-172.87" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-106.05" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-86.17" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-79.91" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-127.33" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-235.41" r="2.4" fill="#006d778c"/>
<circle cx="205.5" cy="-174.18" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-107.33" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-222.99" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.28" r="2.4" fill="#006d778c"/>
<circle cx="154.35" cy="-108.07" r="2.4" fill="#006d778c"/>
<circle cx="136.2" cy="-96.72" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-93.23" r="2.4" fill="#006d778c"/>
<circle cx="120.53" cy="-85.88" r="2.4" fill="#006d778c"/>
<circle cx="198.9" cy="-161.62" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-99.64" r="2.4" fill="#006d778c"/>
<circle cx="166.73" cy="-119.11" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-144.88" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-89.57" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-111.81" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-96.37" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-135.66" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-87.61" r="2.4" fill="#006d778c"/>
<circle cx="143.62" cy="-104.93" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-85.05" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-134.17" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-87.83" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.41" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.54" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-92.39" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-137.84" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-87.11" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-108.12" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-140" r="2.4" fill="#006d778c"/>
<circle cx="156" cy="-112.96" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-92.86" r="2.4" fill="#006d778c"/>
<circle cx="189" cy="-164.4" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.6" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-145.55" r="2.4" fill="#006d778c"/>
<circle cx="166.73" cy="-131.98" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-108.22" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-127.48" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-91.17" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-84.23" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.59" r="2.4" fill="#006d778c"/>
<circle cx="182.4" cy="-170.22" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-85.53" r="2.4" fill="#006d778c"/>
<circle cx="141.15" cy="-100.31" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-84.6" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-84.65" r="2.4" fill="#006d778c"/>
<circle cx="151.05" cy="-109.39" r="2.4" fill="#006d778c"/>
<circle cx="127.95" cy="-88.39" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-92.12" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.28" r="2.4" fill="#006d778c"/>
<circle cx="195.6" cy="-161.74" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-84.9" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.5" r="2.4" fill="#006d778c"/>
<circle cx="169.2" cy="-119.95" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-127.33" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-123.85" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-84.85" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-96.6" r="2.4" fill="#006d778c"/>
<circle cx="179.93" cy="-170.84" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-82.32" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-150.09" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-100.05" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-100.4" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-145.07" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-84.85" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-83.68" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-85.74" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-100.01" r="2.4" fill="#006d778c"/>
<circle cx="196.42" cy="-177.62" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-91.05" r="2.4" fill="#006d778c"/>
<circle cx="178.27" cy="-171.22" r="2.4" fill="#006d778c"/>
<circle cx="154.35" cy="-112" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.6" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-137.98" r="2.4" fill="#006d778c"/>
<circle cx="152.7" cy="-109.25" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.05" r="2.4" fill="#006d778c"/>
<circle cx="118.88" cy="-84.75" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-94.48" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-144.02" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-183.21" r="2.4" fill="#006d778c"/>
<circle cx="122.18" cy="-86.54" r="2.4" fill="#006d778c"/>
<circle cx="217.05" cy="-216.82" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-83.61" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-123.69" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-104.85" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-88.78" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-90.08" r="2.4" fill="#006d778c"/>
<circle cx="191.48" cy="-293.32" r="2.4" fill="#006d778c"/>
<circle cx="182.4" cy="-190.91" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-115.37" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-111.93" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-82.23" r="2.4" fill="#006d778c"/>
<circle cx="219.53" cy="-203.51" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-100.73" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-87.09" r="2.4" fill="#006d778c"/>
<circle cx="217.88" cy="-176.97" r="2.4" fill="#006d778c"/>
<circle cx="193.12" cy="-152.96" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-212.66" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-151.97" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-89.05" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-84.23" r="2.4" fill="#006d778c"/>
<circle cx="196.42" cy="-170.12" r="2.4" fill="#006d778c"/>
<circle cx="255.82" cy="-294.38" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-167.8" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-107.5" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-234.57" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-89.95" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-106.82" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-106.58" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-108.07" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-86.73" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.95" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-142.35" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-108.38" r="2.4" fill="#006d778c"/>
<circle cx="154.35" cy="-110.52" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-179.29" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-92.05" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-85.5" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-180.5" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-113.12" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-105.18" r="2.4" fill="#006d778c"/>
<circle cx="221.18" cy="-172.94" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-128.02" r="2.4" fill="#006d778c"/>
<circle cx="255" cy="-206.3" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-91.38" r="2.4" fill="#006d778c"/>
<circle cx="231.9" cy="-178.57" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-83.98" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-188.26" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-97.93" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-104.8" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-85.77" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.35" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-99.74" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-82.19" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-94.46" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-87.73" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-160.94" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-82.48" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-204.7" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-89.75" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-112.55" r="2.4" fill="#006d778c"/>
<circle cx="202.2" cy="-159.66" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-84.56" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-104.74" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-132.35" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-100.88" r="2.4" fill="#006d778c"/>
<circle cx="223.65" cy="-221.7" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-177" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-124.51" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-182.54" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-116.58" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-88.43" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.83" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-96.78" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-106.6" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-90.47" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-113.54" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-84.18" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-120.26" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-86.39" r="2.4" fill="#006d778c"/>
<circle cx="154.35" cy="-115.49" r="2.4" fill="#006d778c"/>
<circle cx="134.55" cy="-92.43" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-82.48" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-80.79" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-101.79" r="2.4" fill="#006d778c"/>
<circle cx="183.23" cy="-149.03" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-93.23" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-107.5" r="2.4" fill="#006d778c"/>
<circle cx="231.07" cy="-219.84" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-91.44" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-87.15" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.28" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-99.42" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-84.24" r="2.4" fill="#006d778c"/>
<circle cx="169.2" cy="-128.23" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-85.07" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-103.96" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-146.46" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-259.87" r="2.4" fill="#006d778c"/>
<circle cx="175.8" cy="-194.01" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-93.65" r="2.4" fill="#006d778c"/>
<circle cx="127.95" cy="-96.42" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-94.9" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.4" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-88.83" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-83.96" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-144.53" r="2.4" fill="#006d778c"/>
<circle cx="178.27" cy="-137.7" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-228.01" r="2.4" fill="#006d778c"/>
<circle cx="156" cy="-112.11" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-85.93" r="2.4" fill="#006d778c"/>
<circle cx="185.7" cy="-117.87" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-107.45" r="2.4" fill="#006d778c"/>
<circle cx="255.82" cy="-289.87" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-105.46" r="2.4" fill="#006d778c"/>
<circle cx="185.7" cy="-168.06" r="2.4" fill="#006d778c"/>
<circle cx="142.8" cy="-98.88" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-93.75" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-165.92" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-219.61" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-85.24" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-122.62" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-117.12" r="2.4" fill="#006d778c"/>
<circle cx="154.35" cy="-108.55" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-87.35" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-161.03" r="2.4" fill="#006d778c"/>
<circle cx="159.3" cy="-109.28" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-85.41" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-130.11" r="2.4" fill="#006d778c"/>
<circle cx="180.75" cy="-152.08" r="2.4" fill="#006d778c"/>
<circle cx="199.73" cy="-165.94" r="2.4" fill="#006d778c"/>
<circle cx="179.1" cy="-147.19" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-101.39" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-99.57" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-215.54" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-122.13" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-199.14" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-107.11" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-190.1" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-90.1" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-156.52" r="2.4" fill="#006d778c"/>
<circle cx="140.32" cy="-103" r="2.4" fill="#006d778c"/>
<circle cx="266.55" cy="-273.71" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-97.63" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-139.68" r="2.4" fill="#006d778c"/>
<circle cx="142.8" cy="-103.72" r="2.4" fill="#006d778c"/>
<circle cx="138.68" cy="-93.22" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-109.04" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-91.75" r="2.4" fill="#006d778c"/>
<circle cx="165.9" cy="-125.65" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-180.56" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-107.27" r="2.4" fill="#006d778c"/>
<circle cx="168.38" cy="-118.74" r="2.4" fill="#006d778c"/>
<circle cx="205.5" cy="-188.68" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-98.31" r="2.4" fill="#006d778c"/>
<circle cx="270.67" cy="-281.69" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-86.17" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-100.33" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-104.18" r="2.4" fill="#006d778c"/>
<circle cx="231.9" cy="-253.72" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-90.03" r="2.4" fill="#006d778c"/>
<circle cx="180.75" cy="-137.49" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-97.4" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-86.62" r="2.4" fill="#006d778c"/>
<circle cx="198.07" cy="-155.19" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-90.87" r="2.4" fill="#006d778c"/>
<circle cx="187.35" cy="-216.74" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-113.34" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-87.76" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-87.71" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-169.7" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-87.18" r="2.4" fill="#006d778c"/>
<circle cx="266.55" cy="-287" r="2.4" fill="#006d778c"/>
<circle cx="170.02" cy="-142.58" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-82.22" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-98.02" r="2.4" fill="#006d778c"/>
<circle cx="137.02" cy="-103.75" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-132.74" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-84.24" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-89.3" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-90.47" r="2.4" fill="#006d778c"/>
<circle cx="185.7" cy="-136.26" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-88.75" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-126.87" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-153.13" r="2.4" fill="#006d778c"/>
<circle cx="137.02" cy="-120.55" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-119.08" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-164.36" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-117.5" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-113.9" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-134.59" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-88.35" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-87.04" r="2.4" fill="#006d778c"/>
<circle cx="231.07" cy="-190.03" r="2.4" fill="#006d778c"/>
<circle cx="113.93" cy="-84.13" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-162.96" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-97.77" r="2.4" fill="#006d778c"/>
<circle cx="240.98" cy="-281.69" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-107.67" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-86.39" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-83.91" r="2.4" fill="#006d778c"/>
<circle cx="216.23" cy="-205.29" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-83.59" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-103.05" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.51" r="2.4" fill="#006d778c"/>
<circle cx="176.62" cy="-132.8" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-86.29" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-144.78" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-85.53" r="2.4" fill="#006d778c"/>
<circle cx="184.88" cy="-189.8" r="2.4" fill="#006d778c"/>
<circle cx="165.08" cy="-120.13" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-122.9" r="2.4" fill="#006d778c"/>
<circle cx="217.05" cy="-248.14" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-91.01" r="2.4" fill="#006d778c"/>
<circle cx="218.7" cy="-172.54" r="2.4" fill="#006d778c"/>
<circle cx="199.73" cy="-170.74" r="2.4" fill="#006d778c"/>
<circle cx="136.2" cy="-101.33" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-88.36" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-84.05" r="2.4" fill="#006d778c"/>
<circle cx="158.48" cy="-115.91" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-148.21" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-83.68" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-188.55" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-86.71" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-135.24" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-89.18" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-91.24" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-138.72" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-146.02" r="2.4" fill="#006d778c"/>
<circle cx="194.77" cy="-181.08" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-120.47" r="2.4" fill="#006d778c"/>
<circle cx="224.48" cy="-201.49" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-118.24" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-89.7" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-110.1" r="2.4" fill="#006d778c"/>
<circle cx="144.45" cy="-116.92" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-189.7" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.42" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-85" r="2.4" fill="#006d778c"/>
<circle cx="136.2" cy="-100.01" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-86.99" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-169.06" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-107.93" r="2.4" fill="#006d778c"/>
<circle cx="111.45" cy="-85.57" r="2.4" fill="#006d778c"/>
<circle cx="140.32" cy="-100.04" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-86.81" r="2.4" fill="#006d778c"/>
<circle cx="193.12" cy="-184.29" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-99.83" r="2.4" fill="#006d778c"/>
<circle cx="279.75" cy="-246.86" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-144.79" r="2.4" fill="#006d778c"/>
<circle cx="188.18" cy="-136.85" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-229.41" r="2.4" fill="#006d778c"/>
<circle cx="133.73" cy="-99.49" r="2.4" fill="#006d778c"/>
<circle cx="165.9" cy="-129.07" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.29" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-97.34" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-86.03" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-86.03" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-90.47" r="2.4" fill="#006d778c"/>
<circle cx="218.7" cy="-217.08" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-90.17" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-119.47" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-90.04" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-135.98" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-99.57" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-87.44" r="2.4" fill="#006d778c"/>
<circle cx="224.48" cy="-239.49" r="2.4" fill="#006d778c"/>
<circle cx="157.65" cy="-127.22" r="2.4" fill="#006d778c"/>
<circle cx="139.5" cy="-97.84" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-81.57" r="2.4" fill="#006d778c"/>
<circle cx="283.88" cy="-312.79" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-198.78" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-87.53" r="2.4" fill="#006d778c"/>
<circle cx="256.65" cy="-245.93" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-194.67" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-107.45" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-151.6" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-86.8" r="2.4" fill="#006d778c"/>
<circle cx="111.45" cy="-83.21" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-126.71" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-102.91" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-99.17" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-92.28" r="2.4" fill="#006d778c"/>
<circle cx="119.7" cy="-90.79" r="2.4" fill="#006d778c"/>
<circle cx="118.88" cy="-85.39" r="2.4" fill="#006d778c"/>
<circle cx="257.47" cy="-300.66" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-92.06" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-98.33" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-81.81" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.19" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-144" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-195.92" r="2.4" fill="#006d778c"/>
<circle cx="192.3" cy="-168.61" r="2.4" fill="#006d778c"/>
<circle cx="199.73" cy="-165.79" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-84.07" r="2.4" fill="#006d778c"/>
<circle cx="230.25" cy="-204.85" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-90.47" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-130.05" r="2.4" fill="#006d778c"/>
<circle cx="179.93" cy="-195.35" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.91" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-80.76" r="2.4" fill="#006d778c"/>
<circle cx="193.95" cy="-229.25" r="2.4" fill="#006d778c"/>
<circle cx="151.05" cy="-134.62" r="2.4" fill="#006d778c"/>
<circle cx="156" cy="-105.88" r="2.4" fill="#006d778c"/>
<circle cx="125.48" cy="-84.57" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-160.11" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-81.67" r="2.4" fill="#006d778c"/>
<circle cx="130.43" cy="-89.11" r="2.4" fill="#006d778c"/>
<circle cx="151.05" cy="-112.68" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-81.96" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-84.94" r="2.4" fill="#006d778c"/>
<circle cx="197.25" cy="-147.08" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-89.85" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-157.13" r="2.4" fill="#006d778c"/>
<circle cx="215.4" cy="-235.01" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-110.23" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-81.71" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-168.46" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-169.2" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-108" r="2.4" fill="#006d778c"/>
<circle cx="190.65" cy="-168.17" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-83.19" r="2.4" fill="#006d778c"/>
<circle cx="121.35" cy="-84.21" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-80" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-97.29" r="2.4" fill="#006d778c"/>
<circle cx="152.7" cy="-101.33" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-98.51" r="2.4" fill="#006d778c"/>
<circle cx="156.82" cy="-119.78" r="2.4" fill="#006d778c"/>
<circle cx="261.6" cy="-266.89" r="2.4" fill="#006d778c"/>
<circle cx="249.22" cy="-322.43" r="2.4" fill="#006d778c"/>
<circle cx="206.32" cy="-175.91" r="2.4" fill="#006d778c"/>
<circle cx="123" cy="-89.85" r="2.4" fill="#006d778c"/>
<circle cx="152.7" cy="-114.15" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-112.24" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-83.32" r="2.4" fill="#006d778c"/>
<circle cx="196.42" cy="-161.62" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-90.12" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-100.3" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-87.31" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-87.53" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-139.2" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-166.89" r="2.4" fill="#006d778c"/>
<circle cx="183.23" cy="-137.37" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-148.04" r="2.4" fill="#006d778c"/>
<circle cx="260.77" cy="-264.75" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-84.6" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-177.84" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-81.94" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-106.89" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-81.12" r="2.4" fill="#006d778c"/>
<circle cx="283.05" cy="-292.5" r="2.4" fill="#006d778c"/>
<circle cx="154.35" cy="-121.6" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-103.37" r="2.4" fill="#006d778c"/>
<circle cx="149.4" cy="-123.79" r="2.4" fill="#006d778c"/>
<circle cx="182.4" cy="-138.58" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-109.99" r="2.4" fill="#006d778c"/>
<circle cx="192.3" cy="-171.17" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-132.92" r="2.4" fill="#006d778c"/>
<circle cx="127.95" cy="-93.4" r="2.4" fill="#006d778c"/>
<circle cx="153.52" cy="-101.25" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-272.34" r="2.4" fill="#006d778c"/>
<circle cx="198.9" cy="-163.43" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-85.38" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-108.21" r="2.4" fill="#006d778c"/>
<circle cx="109.8" cy="-82.62" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-270.32" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-85.39" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-81.21" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-89.03" r="2.4" fill="#006d778c"/>
<circle cx="142.8" cy="-119.23" r="2.4" fill="#006d778c"/>
<circle cx="173.32" cy="-251.89" r="2.4" fill="#006d778c"/>
<circle cx="160.12" cy="-111.23" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-90.04" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-92.81" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-89.56" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-82.67" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-81.9" r="2.4" fill="#006d778c"/>
<circle cx="147.75" cy="-151.16" r="2.4" fill="#006d778c"/>
<circle cx="182.4" cy="-138.81" r="2.4" fill="#006d778c"/>
<circle cx="139.5" cy="-99.94" r="2.4" fill="#006d778c"/>
<circle cx="155.18" cy="-123.66" r="2.4" fill="#006d778c"/>
<circle cx="132.9" cy="-89.75" r="2.4" fill="#006d778c"/>
<circle cx="131.25" cy="-91.09" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-83.43" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-86.92" r="2.4" fill="#006d778c"/>
<circle cx="114.75" cy="-86.6" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-87.36" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-113.51" r="2.4" fill="#006d778c"/>
<circle cx="166.73" cy="-145.48" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-83.14" r="2.4" fill="#006d778c"/>
<circle cx="172.5" cy="-158.5" r="2.4" fill="#006d778c"/>
<circle cx="148.57" cy="-103.85" r="2.4" fill="#006d778c"/>
<circle cx="199.73" cy="-173.29" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-86.74" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-93.01" r="2.4" fill="#006d778c"/>
<circle cx="126.3" cy="-88.79" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-85.52" r="2.4" fill="#006d778c"/>
<circle cx="124.65" cy="-89.66" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-84.56" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-88.53" r="2.4" fill="#006d778c"/>
<circle cx="152.7" cy="-125.05" r="2.4" fill="#006d778c"/>
<circle cx="166.73" cy="-120.61" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-136.67" r="2.4" fill="#006d778c"/>
<circle cx="176.62" cy="-150.54" r="2.4" fill="#006d778c"/>
<circle cx="132.07" cy="-93.99" r="2.4" fill="#006d778c"/>
<circle cx="189.83" cy="-158.39" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-109.55" r="2.4" fill="#006d778c"/>
<circle cx="135.38" cy="-90.59" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-140.97" r="2.4" fill="#006d778c"/>
<circle cx="123.82" cy="-88.25" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-86.74" r="2.4" fill="#006d778c"/>
<circle cx="112.28" cy="-82.38" r="2.4" fill="#006d778c"/>
<circle cx="213.75" cy="-199.2" r="2.4" fill="#006d778c"/>
<circle cx="164.25" cy="-125.37" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-142.38" r="2.4" fill="#006d778c"/>
<circle cx="150.23" cy="-122.63" r="2.4" fill="#006d778c"/>
<circle cx="174.98" cy="-164.15" r="2.4" fill="#006d778c"/>
<circle cx="193.12" cy="-147.76" r="2.4" fill="#006d778c"/>
<circle cx="108.97" cy="-81.94" r="2.4" fill="#006d778c"/>
<circle cx="177.45" cy="-130.82" r="2.4" fill="#006d778c"/>
<circle cx="174.15" cy="-162.2" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-87.87" r="2.4" fill="#006d778c"/>
<circle cx="178.27" cy="-134.41" r="2.4" fill="#006d778c"/>
<circle cx="151.88" cy="-106.72" r="2.4" fill="#006d778c"/>
<circle cx="115.57" cy="-86.22" r="2.4" fill="#006d778c"/>
<circle cx="117.22" cy="-88.27" r="2.4" fill="#006d778c"/>
<circle cx="187.35" cy="-129.52" r="2.4" fill="#006d778c"/>
<circle cx="118.05" cy="-85.52" r="2.4" fill="#006d778c"/>
<circle cx="214.57" cy="-282.87" r="2.4" fill="#006d778c"/>
<circle cx="168.38" cy="-118.74" r="2.4" fill="#006d778c"/>
<circle cx="116.4" cy="-87.38" r="2.4" fill="#006d778c"/>
<text x="530" y="-376.35" textLength="269.78" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">B    Log scales and log-log fit</text>
<path d="M 554.58 -75 L 554.58 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 554.58 -75 L 554.58 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="554.58" y="-47.58" textLength="31.25" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">0.25</text>
<path d="M 630.94 -75 L 630.94 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 630.94 -75 L 630.94 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="630.94" y="-47.58" textLength="22.54" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">0.5</text>
<path d="M 707.29 -75 L 707.29 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 707.29 -75 L 707.29 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="707.29" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">1</text>
<path d="M 783.65 -75 L 783.65 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 783.65 -75 L 783.65 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="783.65" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">2</text>
<path d="M 860 -75 L 860 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 860 -75 L 860 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="860" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">4</text>
<path d="M 530 -75 L 860 -75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="695" y="-19.59" textLength="84.9" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">Weight (ct)</text>
<path d="M 530 -102.46 L 860 -102.46" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 530 -102.46 L 525 -102.46" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="521" y="-95.54" textLength="26.05" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">500</text>
<path d="M 530 -139.72 L 860 -139.72" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 530 -139.72 L 525 -139.72" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="521" y="-132.8" textLength="33.58" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">1000</text>
<path d="M 530 -176.98 L 860 -176.98" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 530 -176.98 L 525 -176.98" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="521" y="-170.06" textLength="34.72" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">2000</text>
<path d="M 530 -226.23 L 860 -226.23" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 530 -226.23 L 525 -226.23" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="521" y="-219.31" textLength="34.72" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">5000</text>
<path d="M 530 -263.49 L 860 -263.49" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 530 -263.49 L 525 -263.49" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="521" y="-256.57" textLength="42.26" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">10000</text>
<path d="M 530 -300.75 L 860 -300.75" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 530 -300.75 L 525 -300.75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="521" y="-293.83" textLength="43.39" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">20000</text>
<path d="M 530 -350 L 860 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 530 -350 L 525 -350" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="521" y="-343.08" textLength="43.39" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">50000</text>
<path d="M 530 -75 L 530 -350" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="461.11" y="-205.58" transform="rotate(-90 461.11 -212.5)" textLength="88.42" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">Price (USD)</text>
<circle cx="740.35" cy="-234.78" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-118.83" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-183.26" r="2.4" fill="#006d778c"/>
<circle cx="558.9" cy="-110.44" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-124.4" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-288.61" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-135.12" r="2.4" fill="#006d778c"/>
<circle cx="796.62" cy="-292.46" r="2.4" fill="#006d778c"/>
<circle cx="554.58" cy="-123.53" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-201.24" r="2.4" fill="#006d778c"/>
<circle cx="784.19" cy="-283.19" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-241.87" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-202.11" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-215.09" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-165.95" r="2.4" fill="#006d778c"/>
<circle cx="732.75" cy="-257.47" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-140.57" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-92.96" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-204.83" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-169.92" r="2.4" fill="#006d778c"/>
<circle cx="785.29" cy="-273.14" r="2.4" fill="#006d778c"/>
<circle cx="745.14" cy="-244.22" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-83.74" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-264.36" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-107.78" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-164.44" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-146.38" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-226.23" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-105.59" r="2.4" fill="#006d778c"/>
<circle cx="554.58" cy="-109.97" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-96.44" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-222.54" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-170.65" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-104.98" r="2.4" fill="#006d778c"/>
<circle cx="756.98" cy="-265.84" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-204.38" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-215.8" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-213.52" r="2.4" fill="#006d778c"/>
<circle cx="714.74" cy="-220.84" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-137.3" r="2.4" fill="#006d778c"/>
<circle cx="677.06" cy="-210.51" r="2.4" fill="#006d778c"/>
<circle cx="682.71" cy="-189.59" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-170.35" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-135.29" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-282.94" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-201.82" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-269.4" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-144.2" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-103.1" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-272.46" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-172.64" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-134.47" r="2.4" fill="#006d778c"/>
<circle cx="652.84" cy="-157.03" r="2.4" fill="#006d778c"/>
<circle cx="757.68" cy="-237.74" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-119.54" r="2.4" fill="#006d778c"/>
<circle cx="733.62" cy="-258.34" r="2.4" fill="#006d778c"/>
<circle cx="689.39" cy="-186.15" r="2.4" fill="#006d778c"/>
<circle cx="793.14" cy="-294.61" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-197.3" r="2.4" fill="#006d778c"/>
<circle cx="727.37" cy="-247.09" r="2.4" fill="#006d778c"/>
<circle cx="678.5" cy="-195.94" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-172.52" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-233.98" r="2.4" fill="#006d778c"/>
<circle cx="737.04" cy="-255.27" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-194.05" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-176.16" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-177.64" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-152.94" r="2.4" fill="#006d778c"/>
<circle cx="765.74" cy="-283.26" r="2.4" fill="#006d778c"/>
<circle cx="760.43" cy="-270.66" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-255.48" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-201.14" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-114.97" r="2.4" fill="#006d778c"/>
<circle cx="717.79" cy="-235.02" r="2.4" fill="#006d778c"/>
<circle cx="720.75" cy="-225.38" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-100.04" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-219.7" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-201.9" r="2.4" fill="#006d778c"/>
<circle cx="754.14" cy="-262.53" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-220.76" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-193.98" r="2.4" fill="#006d778c"/>
<circle cx="808.23" cy="-283.47" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-114.45" r="2.4" fill="#006d778c"/>
<circle cx="786.9" cy="-290.74" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-140.57" r="2.4" fill="#006d778c"/>
<circle cx="736.19" cy="-242.8" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-133.51" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-121.31" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-202.52" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-186.78" r="2.4" fill="#006d778c"/>
<circle cx="731.87" cy="-242.62" r="2.4" fill="#006d778c"/>
<circle cx="768.94" cy="-249.05" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-228.42" r="2.4" fill="#006d778c"/>
<circle cx="597.77" cy="-131.8" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-200.48" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-143.65" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-126.29" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-197.81" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-134.71" r="2.4" fill="#006d778c"/>
<circle cx="719.77" cy="-245.42" r="2.4" fill="#006d778c"/>
<circle cx="685.43" cy="-188.95" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-228.95" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-123.75" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-246.17" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-191.55" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-260.92" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-207.42" r="2.4" fill="#006d778c"/>
<circle cx="724.59" cy="-225.3" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-138.74" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-97.27" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-213.59" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-110.34" r="2.4" fill="#006d778c"/>
<circle cx="702.79" cy="-215.02" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-224.01" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-197.35" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-145.18" r="2.4" fill="#006d778c"/>
<circle cx="643.42" cy="-153.28" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-169.37" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-148.93" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-110.53" r="2.4" fill="#006d778c"/>
<circle cx="724.59" cy="-257.51" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-153.61" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-195.48" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-212.91" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-117.22" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-198.01" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-98.56" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-216.25" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-212.44" r="2.4" fill="#006d778c"/>
<circle cx="756.28" cy="-264.61" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-132.91" r="2.4" fill="#006d778c"/>
<circle cx="684.08" cy="-204.78" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-144.94" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-121.76" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-120.08" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-151.19" r="2.4" fill="#006d778c"/>
<circle cx="651.02" cy="-174.87" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-140.41" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-269.61" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-233.66" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-167.67" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-98.33" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-125.32" r="2.4" fill="#006d778c"/>
<circle cx="730.09" cy="-209.93" r="2.4" fill="#006d778c"/>
<circle cx="677.06" cy="-199.91" r="2.4" fill="#006d778c"/>
<circle cx="698.11" cy="-204.62" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-246.87" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-102.35" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-129.9" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-188.65" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-111.63" r="2.4" fill="#006d778c"/>
<circle cx="674.12" cy="-187" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-125.32" r="2.4" fill="#006d778c"/>
<circle cx="754.14" cy="-260.3" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-267.29" r="2.4" fill="#006d778c"/>
<circle cx="717.79" cy="-246.36" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-247.22" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-223.63" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-119.22" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-210.97" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-139.45" r="2.4" fill="#006d778c"/>
<circle cx="677.06" cy="-195.79" r="2.4" fill="#006d778c"/>
<circle cx="558.9" cy="-111.99" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-182.46" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-151.28" r="2.4" fill="#006d778c"/>
<circle cx="721.72" cy="-210.55" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-173.48" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-190.52" r="2.4" fill="#006d778c"/>
<circle cx="684.08" cy="-206.76" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-114.8" r="2.4" fill="#006d778c"/>
<circle cx="591.65" cy="-118.11" r="2.4" fill="#006d778c"/>
<circle cx="785.29" cy="-295.43" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-122.95" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-127.05" r="2.4" fill="#006d778c"/>
<circle cx="756.98" cy="-255.35" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-184.63" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-120.54" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-252.66" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-240.76" r="2.4" fill="#006d778c"/>
<circle cx="647.29" cy="-150.98" r="2.4" fill="#006d778c"/>
<circle cx="763.12" cy="-264.2" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-137.97" r="2.4" fill="#006d778c"/>
<circle cx="785.29" cy="-294.34" r="2.4" fill="#006d778c"/>
<circle cx="775.65" cy="-262.35" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-172.7" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-98.9" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-117.95" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-151.71" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-136.9" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-209.53" r="2.4" fill="#006d778c"/>
<circle cx="747.46" cy="-227.93" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-216.48" r="2.4" fill="#006d778c"/>
<circle cx="766.39" cy="-263.35" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-184.28" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-108.65" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-235.48" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-205.56" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-131.92" r="2.4" fill="#006d778c"/>
<circle cx="788.49" cy="-281.32" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-134.77" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-143.8" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-239.22" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-147.37" r="2.4" fill="#006d778c"/>
<circle cx="723.64" cy="-220.03" r="2.4" fill="#006d778c"/>
<circle cx="698.11" cy="-212.5" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-189.29" r="2.4" fill="#006d778c"/>
<circle cx="718.79" cy="-244.02" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-187.66" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-109.88" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-230.27" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-132.6" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-208.63" r="2.4" fill="#006d778c"/>
<circle cx="730.99" cy="-230.79" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-132.05" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-130.35" r="2.4" fill="#006d778c"/>
<circle cx="737.04" cy="-248.22" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-192.77" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-167.44" r="2.4" fill="#006d778c"/>
<circle cx="597.77" cy="-99.02" r="2.4" fill="#006d778c"/>
<circle cx="698.11" cy="-218.43" r="2.4" fill="#006d778c"/>
<circle cx="765.74" cy="-269.85" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-131.98" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-214.3" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-117.87" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-155.33" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-130.85" r="2.4" fill="#006d778c"/>
<circle cx="651.02" cy="-179.9" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-183.43" r="2.4" fill="#006d778c"/>
<circle cx="567.06" cy="-116.23" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-172.81" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-141.04" r="2.4" fill="#006d778c"/>
<circle cx="732.75" cy="-223.38" r="2.4" fill="#006d778c"/>
<circle cx="558.9" cy="-112.26" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-267.08" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-125.32" r="2.4" fill="#006d778c"/>
<circle cx="597.77" cy="-129.9" r="2.4" fill="#006d778c"/>
<circle cx="603.57" cy="-145.66" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-215.13" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-202.17" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-107.78" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-215.5" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-194.42" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-186.98" r="2.4" fill="#006d778c"/>
<circle cx="727.37" cy="-234.63" r="2.4" fill="#006d778c"/>
<circle cx="619.33" cy="-129.38" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-222.77" r="2.4" fill="#006d778c"/>
<circle cx="686.76" cy="-194.87" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-128.39" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-124.54" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-258.52" r="2.4" fill="#006d778c"/>
<circle cx="765.74" cy="-287.28" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-202.89" r="2.4" fill="#006d778c"/>
<circle cx="597.77" cy="-141.88" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-144.2" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-241.37" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-246.64" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-176.44" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-214.53" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-200.74" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-136.1" r="2.4" fill="#006d778c"/>
<circle cx="645.37" cy="-191.33" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-99.47" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-175.34" r="2.4" fill="#006d778c"/>
<circle cx="567.06" cy="-116.23" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-141.72" r="2.4" fill="#006d778c"/>
<circle cx="786.37" cy="-292.93" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-130.6" r="2.4" fill="#006d778c"/>
<circle cx="785.29" cy="-295.44" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-253.58" r="2.4" fill="#006d778c"/>
<circle cx="741.16" cy="-257.69" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-114.45" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-107.78" r="2.4" fill="#006d778c"/>
<circle cx="800.47" cy="-284.24" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-200.46" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-112.26" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-253.08" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-126.98" r="2.4" fill="#006d778c"/>
<circle cx="784.19" cy="-291.3" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-131.04" r="2.4" fill="#006d778c"/>
<circle cx="732.75" cy="-236.01" r="2.4" fill="#006d778c"/>
<circle cx="658.13" cy="-194.81" r="2.4" fill="#006d778c"/>
<circle cx="647.29" cy="-210.64" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-101.59" r="2.4" fill="#006d778c"/>
<circle cx="783.65" cy="-286.88" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-246.25" r="2.4" fill="#006d778c"/>
<circle cx="727.37" cy="-254.35" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-139.88" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-211.36" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-239.84" r="2.4" fill="#006d778c"/>
<circle cx="738.7" cy="-242.69" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-208.78" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-174.67" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-132.29" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-111.9" r="2.4" fill="#006d778c"/>
<circle cx="791.61" cy="-283.59" r="2.4" fill="#006d778c"/>
<circle cx="733.62" cy="-229.21" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-212.36" r="2.4" fill="#006d778c"/>
<circle cx="712.66" cy="-221.58" r="2.4" fill="#006d778c"/>
<circle cx="746.69" cy="-255.37" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-187.88" r="2.4" fill="#006d778c"/>
<circle cx="658.13" cy="-190.81" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-127.32" r="2.4" fill="#006d778c"/>
<circle cx="628.71" cy="-149.07" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-172.7" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-101.37" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-114.54" r="2.4" fill="#006d778c"/>
<circle cx="727.37" cy="-246.44" r="2.4" fill="#006d778c"/>
<circle cx="737.04" cy="-233.69" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-120.54" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-158.3" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-139.82" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-118.59" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-173.94" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-147.6" r="2.4" fill="#006d778c"/>
<circle cx="717.79" cy="-244.1" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-284.03" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-193.62" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-232.58" r="2.4" fill="#006d778c"/>
<circle cx="733.62" cy="-233.18" r="2.4" fill="#006d778c"/>
<circle cx="719.77" cy="-226.42" r="2.4" fill="#006d778c"/>
<circle cx="690.68" cy="-194.23" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-145.57" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-124.4" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-227.86" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-111.63" r="2.4" fill="#006d778c"/>
<circle cx="647.29" cy="-170.04" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-102.99" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-104.88" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-111.45" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-108.65" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-183.74" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-143.8" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-184.93" r="2.4" fill="#006d778c"/>
<circle cx="732.75" cy="-263.6" r="2.4" fill="#006d778c"/>
<circle cx="682.71" cy="-191.55" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-100.04" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-146.81" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-122.06" r="2.4" fill="#006d778c"/>
<circle cx="666.42" cy="-171.97" r="2.4" fill="#006d778c"/>
<circle cx="616.85" cy="-139.18" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-202.22" r="2.4" fill="#006d778c"/>
<circle cx="755.57" cy="-250.89" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-235.3" r="2.4" fill="#006d778c"/>
<circle cx="760.43" cy="-276.87" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-196.78" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-131.8" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-155.93" r="2.4" fill="#006d778c"/>
<circle cx="757.68" cy="-257.44" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-189.21" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-185.96" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-119.69" r="2.4" fill="#006d778c"/>
<circle cx="737.04" cy="-254.3" r="2.4" fill="#006d778c"/>
<circle cx="784.19" cy="-288.47" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-129.51" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-223.21" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-253.85" r="2.4" fill="#006d778c"/>
<circle cx="570.93" cy="-100.04" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-242.03" r="2.4" fill="#006d778c"/>
<circle cx="730.99" cy="-238.26" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-119.3" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-167.12" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-253.39" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-197.56" r="2.4" fill="#006d778c"/>
<circle cx="755.57" cy="-244.82" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-260.95" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-207.58" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-121.76" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-113.67" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-164.2" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-223.57" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-165.95" r="2.4" fill="#006d778c"/>
<circle cx="643.42" cy="-203.4" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-198.65" r="2.4" fill="#006d778c"/>
<circle cx="563.06" cy="-120" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-139.34" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-219.35" r="2.4" fill="#006d778c"/>
<circle cx="730.09" cy="-263.48" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-216.28" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-125.39" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-123.31" r="2.4" fill="#006d778c"/>
<circle cx="647.29" cy="-176.03" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-130.47" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-165.22" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-224.92" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-180.13" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-114.71" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-92.05" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-242.07" r="2.4" fill="#006d778c"/>
<circle cx="720.75" cy="-233.54" r="2.4" fill="#006d778c"/>
<circle cx="647.29" cy="-176.3" r="2.4" fill="#006d778c"/>
<circle cx="681.32" cy="-187.95" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-171.55" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-146.05" r="2.4" fill="#006d778c"/>
<circle cx="674.12" cy="-206.03" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-139.45" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-169.37" r="2.4" fill="#006d778c"/>
<circle cx="730.99" cy="-257.15" r="2.4" fill="#006d778c"/>
<circle cx="645.37" cy="-171.79" r="2.4" fill="#006d778c"/>
<circle cx="699.3" cy="-203.07" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-148.43" r="2.4" fill="#006d778c"/>
<circle cx="563.06" cy="-94.6" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-232.76" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-108.26" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-131.11" r="2.4" fill="#006d778c"/>
<circle cx="643.42" cy="-174.5" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-124.82" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-196.2" r="2.4" fill="#006d778c"/>
<circle cx="714.74" cy="-243.67" r="2.4" fill="#006d778c"/>
<circle cx="795.14" cy="-290.07" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-101.48" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-125.39" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-224.09" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-253.25" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-163.79" r="2.4" fill="#006d778c"/>
<circle cx="711.61" cy="-237.37" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-129.83" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-269.65" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-135.24" r="2.4" fill="#006d778c"/>
<circle cx="760.43" cy="-284.66" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-137.58" r="2.4" fill="#006d778c"/>
<circle cx="741.16" cy="-268.26" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-219.39" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-123.97" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-227.12" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-208.29" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-108.65" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-205.67" r="2.4" fill="#006d778c"/>
<circle cx="567.06" cy="-114.71" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-99.7" r="2.4" fill="#006d778c"/>
<circle cx="785.29" cy="-286.42" r="2.4" fill="#006d778c"/>
<circle cx="714.74" cy="-225.68" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-284.41" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-105.89" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-109.6" r="2.4" fill="#006d778c"/>
<circle cx="591.65" cy="-140.99" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-118.59" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-93.21" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-120.93" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-164.68" r="2.4" fill="#006d778c"/>
<circle cx="732.75" cy="-268.23" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-135.06" r="2.4" fill="#006d778c"/>
<circle cx="649.17" cy="-188.84" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-112.97" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-187.29" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-130.35" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-234.71" r="2.4" fill="#006d778c"/>
<circle cx="591.65" cy="-129.64" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-142.9" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-238.37" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-234.02" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-102.89" r="2.4" fill="#006d778c"/>
<circle cx="689.39" cy="-197.19" r="2.4" fill="#006d778c"/>
<circle cx="737.04" cy="-239.23" r="2.4" fill="#006d778c"/>
<circle cx="849.91" cy="-271.78" r="2.4" fill="#006d778c"/>
<circle cx="558.9" cy="-107.09" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-128.19" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-221.75" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-117.87" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-136.16" r="2.4" fill="#006d778c"/>
<circle cx="727.37" cy="-260.3" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-192.24" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-254.22" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-181.34" r="2.4" fill="#006d778c"/>
<circle cx="719.77" cy="-230" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-167.44" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-244.74" r="2.4" fill="#006d778c"/>
<circle cx="643.42" cy="-184.04" r="2.4" fill="#006d778c"/>
<circle cx="721.72" cy="-228.63" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-115.64" r="2.4" fill="#006d778c"/>
<circle cx="645.37" cy="-144.84" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-102.46" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-95.46" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-237.97" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-190.73" r="2.4" fill="#006d778c"/>
<circle cx="649.17" cy="-151.24" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-268.22" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-231.45" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-216.86" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-251.2" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-225.37" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-166.73" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-140.09" r="2.4" fill="#006d778c"/>
<circle cx="597.77" cy="-170.23" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-118.83" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-217.29" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-245.21" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-183.5" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-128.52" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-84.35" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-211.56" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-271.77" r="2.4" fill="#006d778c"/>
<circle cx="744.36" cy="-245.93" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-185.67" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-267.44" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-118.59" r="2.4" fill="#006d778c"/>
<circle cx="679.92" cy="-186.89" r="2.4" fill="#006d778c"/>
<circle cx="643.42" cy="-164.31" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-154.88" r="2.4" fill="#006d778c"/>
<circle cx="597.77" cy="-127.11" r="2.4" fill="#006d778c"/>
<circle cx="737.87" cy="-238.65" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-171.07" r="2.4" fill="#006d778c"/>
<circle cx="699.3" cy="-202.37" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-227.1" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-142.85" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-192.65" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-163.41" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-219.5" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-135.06" r="2.4" fill="#006d778c"/>
<circle cx="659.84" cy="-181.53" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-122.87" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-218.16" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-135.99" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-129.7" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-99.81" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-152.35" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-221.4" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-132.91" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-186.98" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-223.21" r="2.4" fill="#006d778c"/>
<circle cx="682.71" cy="-194.31" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-153.78" r="2.4" fill="#006d778c"/>
<circle cx="727.37" cy="-240.35" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-130.6" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-227.62" r="2.4" fill="#006d778c"/>
<circle cx="699.3" cy="-216.14" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-187.13" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-211.72" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-148.43" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-118.27" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-114.45" r="2.4" fill="#006d778c"/>
<circle cx="719.77" cy="-243.74" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-125.39" r="2.4" fill="#006d778c"/>
<circle cx="654.63" cy="-172.52" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-120.39" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-120.7" r="2.4" fill="#006d778c"/>
<circle cx="674.12" cy="-188.99" r="2.4" fill="#006d778c"/>
<circle cx="621.75" cy="-138.3" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-151.5" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-112.44" r="2.4" fill="#006d778c"/>
<circle cx="734.48" cy="-238.72" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-122.06" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-99.47" r="2.4" fill="#006d778c"/>
<circle cx="702.79" cy="-203.39" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-211.56" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-207.86" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-121.76" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-164" r="2.4" fill="#006d778c"/>
<circle cx="716.78" cy="-244.08" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-105.79" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-230.97" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-171.97" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-172.7" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-227.25" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-121.76" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-114.97" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-126.43" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-171.88" r="2.4" fill="#006d778c"/>
<circle cx="735.34" cy="-247.76" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-148.02" r="2.4" fill="#006d778c"/>
<circle cx="714.74" cy="-244.3" r="2.4" fill="#006d778c"/>
<circle cx="679.92" cy="-192.93" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-130.6" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-221.51" r="2.4" fill="#006d778c"/>
<circle cx="677.06" cy="-188.78" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-117.22" r="2.4" fill="#006d778c"/>
<circle cx="591.65" cy="-121.23" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-158.45" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-226.44" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-250.61" r="2.4" fill="#006d778c"/>
<circle cx="603.57" cy="-130.28" r="2.4" fill="#006d778c"/>
<circle cx="754.85" cy="-265.15" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-114.54" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-207.68" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-181.39" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-139.82" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-144.69" r="2.4" fill="#006d778c"/>
<circle cx="730.09" cy="-288.34" r="2.4" fill="#006d778c"/>
<circle cx="719.77" cy="-254.31" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-197.61" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-192.83" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-105.18" r="2.4" fill="#006d778c"/>
<circle cx="756.98" cy="-259.85" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-173.39" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-132.78" r="2.4" fill="#006d778c"/>
<circle cx="755.57" cy="-247.42" r="2.4" fill="#006d778c"/>
<circle cx="731.87" cy="-232.99" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-263.55" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-232.3" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-140.89" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-118.27" r="2.4" fill="#006d778c"/>
<circle cx="735.34" cy="-243.68" r="2.4" fill="#006d778c"/>
<circle cx="784.19" cy="-288.6" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-242.35" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-185.96" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-271.49" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-144.2" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-184.81" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-184.42" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-186.89" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-131.17" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-116.64" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-225.12" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-187.4" r="2.4" fill="#006d778c"/>
<circle cx="679.92" cy="-190.73" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-248.63" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-151.28" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-125.25" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-249.25" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-194.52" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-181.98" r="2.4" fill="#006d778c"/>
<circle cx="758.37" cy="-245.25" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-212.26" r="2.4" fill="#006d778c"/>
<circle cx="783.65" cy="-261.01" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-149.11" r="2.4" fill="#006d778c"/>
<circle cx="767.03" cy="-248.25" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-116.81" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-253.06" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-167.22" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-181.29" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-126.57" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-112.88" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-171.28" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-104.88" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-158.38" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-135.58" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-238.22" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-106.99" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-260.35" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-143.5" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-193.72" r="2.4" fill="#006d778c"/>
<circle cx="741.16" cy="-237.42" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-120.16" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-181.19" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-216.48" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-173.71" r="2.4" fill="#006d778c"/>
<circle cx="760.43" cy="-266.97" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-247.43" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-208.59" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-250.28" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-199.2" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-138.47" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-115.9" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-164.44" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-184.44" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-146.05" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-195.12" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-118.03" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-203.76" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-129.57" r="2.4" fill="#006d778c"/>
<circle cx="679.92" cy="-197.78" r="2.4" fill="#006d778c"/>
<circle cx="639.41" cy="-152.48" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-106.99" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-93.21" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-175.56" r="2.4" fill="#006d778c"/>
<circle cx="720.75" cy="-230.21" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-154.88" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-185.96" r="2.4" fill="#006d778c"/>
<circle cx="766.39" cy="-266.28" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-149.34" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-133.09" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-118.59" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-170.59" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-118.35" r="2.4" fill="#006d778c"/>
<circle cx="702.79" cy="-212.47" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-122.95" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-179.75" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-228.31" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-279.4" r="2.4" fill="#006d778c"/>
<circle cx="711.61" cy="-255.72" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-156.09" r="2.4" fill="#006d778c"/>
<circle cx="621.75" cy="-163.55" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-159.58" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-119.3" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-140.04" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-116.73" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-226.84" r="2.4" fill="#006d778c"/>
<circle cx="714.74" cy="-221.28" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-269.23" r="2.4" fill="#006d778c"/>
<circle cx="682.71" cy="-193.09" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-127.39" r="2.4" fill="#006d778c"/>
<circle cx="723.64" cy="-200.84" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-185.87" r="2.4" fill="#006d778c"/>
<circle cx="784.19" cy="-287.48" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-182.46" r="2.4" fill="#006d778c"/>
<circle cx="723.64" cy="-242.5" r="2.4" fill="#006d778c"/>
<circle cx="658.13" cy="-169.4" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-156.4" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-241.25" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-266.2" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-123.89" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-206.49" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-199.89" r="2.4" fill="#006d778c"/>
<circle cx="679.92" cy="-187.66" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-133.93" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-238.28" r="2.4" fill="#006d778c"/>
<circle cx="688.08" cy="-188.82" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-124.75" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-214.34" r="2.4" fill="#006d778c"/>
<circle cx="717.79" cy="-232.38" r="2.4" fill="#006d778c"/>
<circle cx="738.7" cy="-241.27" r="2.4" fill="#006d778c"/>
<circle cx="715.77" cy="-228.85" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-174.75" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-170.92" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-264.66" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-205.94" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-257.99" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-185.3" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-253.93" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-144.74" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-235.39" r="2.4" fill="#006d778c"/>
<circle cx="652.84" cy="-177.93" r="2.4" fill="#006d778c"/>
<circle cx="791.1" cy="-283.28" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-166.5" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-222.95" r="2.4" fill="#006d778c"/>
<circle cx="658.13" cy="-179.32" r="2.4" fill="#006d778c"/>
<circle cx="649.17" cy="-154.84" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-188.45" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-150.32" r="2.4" fill="#006d778c"/>
<circle cx="698.11" cy="-209.81" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-249.28" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-185.58" r="2.4" fill="#006d778c"/>
<circle cx="701.64" cy="-201.92" r="2.4" fill="#006d778c"/>
<circle cx="744.36" cy="-253.26" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-168.08" r="2.4" fill="#006d778c"/>
<circle cx="793.64" cy="-285.4" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-128.52" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-172.55" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-180.16" r="2.4" fill="#006d778c"/>
<circle cx="767.03" cy="-277.58" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-144.5" r="2.4" fill="#006d778c"/>
<circle cx="717.79" cy="-221.1" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-165.95" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-130.66" r="2.4" fill="#006d778c"/>
<circle cx="737.04" cy="-234.5" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-147.42" r="2.4" fill="#006d778c"/>
<circle cx="725.52" cy="-265.12" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-194.83" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-135.7" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-135.47" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-243.44" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-133.21" r="2.4" fill="#006d778c"/>
<circle cx="791.1" cy="-286.76" r="2.4" fill="#006d778c"/>
<circle cx="703.94" cy="-225.31" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-105.08" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-167.41" r="2.4" fill="#006d778c"/>
<circle cx="645.37" cy="-179.37" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-216.84" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-118.35" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-141.83" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-146.05" r="2.4" fill="#006d778c"/>
<circle cx="723.64" cy="-220.03" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-139.72" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-211.08" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-233.1" r="2.4" fill="#006d778c"/>
<circle cx="645.37" cy="-204.11" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-202.34" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-240.32" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-200.38" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-195.62" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-218.55" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-138.14" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-132.6" r="2.4" fill="#006d778c"/>
<circle cx="766.39" cy="-253.9" r="2.4" fill="#006d778c"/>
<circle cx="570.93" cy="-117.71" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-239.47" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-166.83" r="2.4" fill="#006d778c"/>
<circle cx="773.86" cy="-285.4" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-186.24" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-129.57" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-116.4" r="2.4" fill="#006d778c"/>
<circle cx="754.14" cy="-260.59" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-114.45" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-178.04" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-113.93" r="2.4" fill="#006d778c"/>
<circle cx="712.66" cy="-216.91" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-129.12" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-227.03" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-125.39" r="2.4" fill="#006d778c"/>
<circle cx="722.69" cy="-253.79" r="2.4" fill="#006d778c"/>
<circle cx="696.9" cy="-203.6" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-206.81" r="2.4" fill="#006d778c"/>
<circle cx="754.85" cy="-275.88" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-147.88" r="2.4" fill="#006d778c"/>
<circle cx="756.28" cy="-245.03" r="2.4" fill="#006d778c"/>
<circle cx="738.7" cy="-244.03" r="2.4" fill="#006d778c"/>
<circle cx="643.42" cy="-174.64" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-138.19" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-117.22" r="2.4" fill="#006d778c"/>
<circle cx="686.76" cy="-198.32" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-229.6" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-114.97" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-253.2" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-131.11" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-219.13" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-141.36" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-148.66" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-222.14" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-227.97" r="2.4" fill="#006d778c"/>
<circle cx="733.62" cy="-249.54" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-204.01" r="2.4" fill="#006d778c"/>
<circle cx="761.11" cy="-259" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-201.31" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-143.3" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-190.1" r="2.4" fill="#006d778c"/>
<circle cx="661.52" cy="-199.64" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-253.74" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-113.32" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-122.58" r="2.4" fill="#006d778c"/>
<circle cx="643.42" cy="-171.88" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-132.35" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-243.08" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-186.66" r="2.4" fill="#006d778c"/>
<circle cx="558.9" cy="-125.6" r="2.4" fill="#006d778c"/>
<circle cx="652.84" cy="-171.94" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-131.55" r="2.4" fill="#006d778c"/>
<circle cx="731.87" cy="-251.14" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-171.49" r="2.4" fill="#006d778c"/>
<circle cx="799.04" cy="-275.48" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-227.04" r="2.4" fill="#006d778c"/>
<circle cx="726.45" cy="-220.54" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-269.72" r="2.4" fill="#006d778c"/>
<circle cx="637.35" cy="-170.74" r="2.4" fill="#006d778c"/>
<circle cx="698.11" cy="-213.31" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-112.53" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-165.81" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-127.86" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-127.86" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-146.05" r="2.4" fill="#006d778c"/>
<circle cx="756.28" cy="-265.25" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-144.99" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-202.81" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-144.55" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-219.78" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-170.92" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-134.35" r="2.4" fill="#006d778c"/>
<circle cx="761.11" cy="-273.12" r="2.4" fill="#006d778c"/>
<circle cx="685.43" cy="-211.45" r="2.4" fill="#006d778c"/>
<circle cx="651.02" cy="-166.99" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-100.04" r="2.4" fill="#006d778c"/>
<circle cx="801.41" cy="-292.93" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-257.84" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-134.71" r="2.4" fill="#006d778c"/>
<circle cx="784.74" cy="-275.18" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-256.02" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-185.87" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-232.04" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-131.48" r="2.4" fill="#006d778c"/>
<circle cx="558.9" cy="-111.99" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-210.92" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-177.78" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-170.04" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-152.01" r="2.4" fill="#006d778c"/>
<circle cx="594.75" cy="-147.14" r="2.4" fill="#006d778c"/>
<circle cx="591.65" cy="-124.68" r="2.4" fill="#006d778c"/>
<circle cx="785.29" cy="-290.12" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-151.32" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-168.15" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-101.92" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-128.66" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-226.42" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-256.58" r="2.4" fill="#006d778c"/>
<circle cx="730.99" cy="-242.82" r="2.4" fill="#006d778c"/>
<circle cx="738.7" cy="-241.18" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-117.38" r="2.4" fill="#006d778c"/>
<circle cx="765.74" cy="-260.41" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-146.05" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-214.29" r="2.4" fill="#006d778c"/>
<circle cx="716.78" cy="-256.33" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-116.4" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-92.96" r="2.4" fill="#006d778c"/>
<circle cx="732.75" cy="-269.67" r="2.4" fill="#006d778c"/>
<circle cx="674.12" cy="-218.57" r="2.4" fill="#006d778c"/>
<circle cx="682.71" cy="-183.21" r="2.4" fill="#006d778c"/>
<circle cx="614.32" cy="-120.24" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-237.71" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-100.82" r="2.4" fill="#006d778c"/>
<circle cx="628.71" cy="-141.1" r="2.4" fill="#006d778c"/>
<circle cx="674.12" cy="-193.9" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-103.1" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-122.28" r="2.4" fill="#006d778c"/>
<circle cx="736.19" cy="-228.77" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-143.85" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-235.79" r="2.4" fill="#006d778c"/>
<circle cx="753.41" cy="-271.64" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-190.29" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-101.15" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-242.73" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-243.16" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-186.78" r="2.4" fill="#006d778c"/>
<circle cx="729.2" cy="-242.57" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-111.9" r="2.4" fill="#006d778c"/>
<circle cx="600.7" cy="-118.19" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-85.39" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-165.68" r="2.4" fill="#006d778c"/>
<circle cx="677.06" cy="-174.64" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-168.56" r="2.4" fill="#006d778c"/>
<circle cx="684.08" cy="-203.19" r="2.4" fill="#006d778c"/>
<circle cx="787.97" cy="-281.41" r="2.4" fill="#006d778c"/>
<circle cx="779.72" cy="-295.07" r="2.4" fill="#006d778c"/>
<circle cx="745.14" cy="-246.86" r="2.4" fill="#006d778c"/>
<circle cx="606.35" cy="-143.85" r="2.4" fill="#006d778c"/>
<circle cx="677.06" cy="-195.96" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-193.27" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-112.7" r="2.4" fill="#006d778c"/>
<circle cx="735.34" cy="-238.65" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-144.84" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-172.49" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-133.75" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-134.71" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-222.55" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-241.82" r="2.4" fill="#006d778c"/>
<circle cx="720.75" cy="-220.99" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-229.48" r="2.4" fill="#006d778c"/>
<circle cx="787.43" cy="-280.8" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-120.39" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-247.87" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-102.99" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-184.93" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-96.19" r="2.4" fill="#006d778c"/>
<circle cx="800.94" cy="-288.14" r="2.4" fill="#006d778c"/>
<circle cx="679.92" cy="-205.32" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-178.64" r="2.4" fill="#006d778c"/>
<circle cx="671.1" cy="-207.79" r="2.4" fill="#006d778c"/>
<circle cx="719.77" cy="-222.03" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-189.93" r="2.4" fill="#006d778c"/>
<circle cx="730.99" cy="-244.27" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-217.01" r="2.4" fill="#006d778c"/>
<circle cx="621.75" cy="-155.37" r="2.4" fill="#006d778c"/>
<circle cx="678.5" cy="-174.47" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-282.91" r="2.4" fill="#006d778c"/>
<circle cx="737.87" cy="-239.76" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-124.61" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-187.11" r="2.4" fill="#006d778c"/>
<circle cx="550.08" cy="-107.97" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-282.36" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-124.68" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-97.03" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-140.78" r="2.4" fill="#006d778c"/>
<circle cx="658.13" cy="-202.52" r="2.4" fill="#006d778c"/>
<circle cx="708.39" cy="-277.03" r="2.4" fill="#006d778c"/>
<circle cx="689.39" cy="-191.8" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-144.55" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-153.61" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-142.8" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-108.36" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-102.67" r="2.4" fill="#006d778c"/>
<circle cx="668" cy="-231.73" r="2.4" fill="#006d778c"/>
<circle cx="719.77" cy="-222.22" r="2.4" fill="#006d778c"/>
<circle cx="651.02" cy="-171.73" r="2.4" fill="#006d778c"/>
<circle cx="681.32" cy="-207.65" r="2.4" fill="#006d778c"/>
<circle cx="635.26" cy="-143.5" r="2.4" fill="#006d778c"/>
<circle cx="630.94" cy="-148.16" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-113.41" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-132.05" r="2.4" fill="#006d778c"/>
<circle cx="574.66" cy="-130.6" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-133.99" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-195.08" r="2.4" fill="#006d778c"/>
<circle cx="699.3" cy="-227.57" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-111.54" r="2.4" fill="#006d778c"/>
<circle cx="707.29" cy="-236.68" r="2.4" fill="#006d778c"/>
<circle cx="669.56" cy="-179.55" r="2.4" fill="#006d778c"/>
<circle cx="738.7" cy="-245.44" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-131.23" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-154.23" r="2.4" fill="#006d778c"/>
<circle cx="616.85" cy="-139.88" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-125.32" r="2.4" fill="#006d778c"/>
<circle cx="611.73" cy="-143.15" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-120.16" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-138.85" r="2.4" fill="#006d778c"/>
<circle cx="677.06" cy="-209.17" r="2.4" fill="#006d778c"/>
<circle cx="699.3" cy="-204.17" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-220.39" r="2.4" fill="#006d778c"/>
<circle cx="712.66" cy="-231.29" r="2.4" fill="#006d778c"/>
<circle cx="633.12" cy="-157.07" r="2.4" fill="#006d778c"/>
<circle cx="728.29" cy="-236.61" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-189.25" r="2.4" fill="#006d778c"/>
<circle cx="641.43" cy="-146.48" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-224.01" r="2.4" fill="#006d778c"/>
<circle cx="609.07" cy="-137.75" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-131.23" r="2.4" fill="#006d778c"/>
<circle cx="563.06" cy="-106.3" r="2.4" fill="#006d778c"/>
<circle cx="751.96" cy="-258.02" r="2.4" fill="#006d778c"/>
<circle cx="695.68" cy="-209.5" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-225.14" r="2.4" fill="#006d778c"/>
<circle cx="672.62" cy="-206.5" r="2.4" fill="#006d778c"/>
<circle cx="710.55" cy="-240.2" r="2.4" fill="#006d778c"/>
<circle cx="731.87" cy="-229.28" r="2.4" fill="#006d778c"/>
<circle cx="545.4" cy="-102.99" r="2.4" fill="#006d778c"/>
<circle cx="713.71" cy="-215.03" r="2.4" fill="#006d778c"/>
<circle cx="709.47" cy="-239.01" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-136.16" r="2.4" fill="#006d778c"/>
<circle cx="714.74" cy="-218.38" r="2.4" fill="#006d778c"/>
<circle cx="675.6" cy="-184.65" r="2.4" fill="#006d778c"/>
<circle cx="578.28" cy="-128.79" r="2.4" fill="#006d778c"/>
<circle cx="585.16" cy="-137.8" r="2.4" fill="#006d778c"/>
<circle cx="725.52" cy="-213.76" r="2.4" fill="#006d778c"/>
<circle cx="588.45" cy="-125.32" r="2.4" fill="#006d778c"/>
<circle cx="752.69" cy="-285.7" r="2.4" fill="#006d778c"/>
<circle cx="701.64" cy="-201.92" r="2.4" fill="#006d778c"/>
<circle cx="581.77" cy="-134.05" r="2.4" fill="#006d778c"/>
<path d="M 545.4 -91.14 L 849.91 -338.06" fill="none" stroke="#b54321" stroke-width="2.29" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 同一列频数决定柱高和半径

论文第 23 页的图 16 比较两种坐标下的净度分布。下表从 ggplot2 的 `diamonds` 全部 53,940 行计数。两图共用右边的色样和频数。SI1 的 13,065 行对应第三根柱和从正上方顺时针数的第三个扇形。

每个扇形占 45°，从圆心量出的半径与频数成正比。背景圆环分别标出 4,000、8,000 和 12,000。半径翻倍时面积变为四倍。若要让面积与频数成正比，见[玫瑰图](pie.md)。

```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(990,420,16) as @t;
page @t:page;
draw @t:background;
["I1","SI2","SI1","VS2","VS1","VVS2","VVS1","IF"] as @names;
[741,9194,13065,12258,8171,5066,3655,1790] as @counts;
["#e8c653","#b9ce61","#85c889","#51b6a6","#2899b0","#2475a5","#315291","#30296e"] as @inks;
zip_strict(@names,@counts,@inks) as @rows;
draw text([85,385],"A    Count by clarity",anchor="west",style=@t:heading);
chart([85,84],[445,350],style=@t:chart,stacked=true,
    x_axis=options(categorical=@names,title="Clarity"),
    y_axis=options(min=0,max=14000,ticks=options(step=2000),grid=true,title="Count")) as @c;
map(@rows,([name,n,ink])=>["bar",options(x=[@name],y=[@n],fill=@ink)]) as @bars;
draw concat(@c,[["items",@bars]]);
draw text([515,385],"B    Count as radius",anchor="west",style=@t:heading);
draw group(at=[658,199]) {
    each [40,80,120] as @r {
        draw circle([0,0],@r,style=@t:chart:grid_style);
    }
    @plot:coord:slices(map(@names,k=>1)) as @angles;
    each zip_strict(@rows,@angles) as [@row,@pair] {
        @row as [@name,@n,@ink];
        draw group(@plot:geom:sectors(@pair,[0,@n/100],@ink));
        draw text(polar(mean(@pair),154),@name,style=@t:label,anchor="center");
    }
}
map(@rows,([name,n,ink])=>[["key",@name],["legend",fmt("%(@name)   %(@n)")],
    ["sample",group([rect([-8,-8],[8,8],stroke="none",fill=@ink)])]]) as @styles;
draw @plot:scale:legend(@names,@styles,@t:label) | with(at=[855,311]);
```

<!-- fig diamond-clarity -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -420 990 420" width="990" height="420">
<rect x="0" y="-420" width="990" height="420" rx="0" fill="#ffffff"/>
<text x="85" y="-376.35" textLength="188.3" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">A    Count by clarity</text>
<path d="M 107.5 -84 L 107.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="107.5" y="-56.58" textLength="13.9" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">I1</text>
<path d="M 152.5 -84 L 152.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="152.5" y="-56.58" textLength="23.92" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">SI2</text>
<path d="M 197.5 -84 L 197.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="197.5" y="-56.58" textLength="22.78" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">SI1</text>
<path d="M 242.5 -84 L 242.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="242.5" y="-56.58" textLength="28.88" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VS2</text>
<path d="M 287.5 -84 L 287.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="287.5" y="-56.58" textLength="27.74" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VS1</text>
<path d="M 332.5 -84 L 332.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="332.5" y="-56.58" textLength="40.18" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VVS2</text>
<path d="M 377.5 -84 L 377.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="377.5" y="-56.58" textLength="39.04" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VVS1</text>
<path d="M 422.5 -84 L 422.5 -79" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="422.5" y="-56.58" textLength="16.29" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">IF</text>
<path d="M 85 -84 L 445 -84" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="265" y="-28.59" textLength="51.62" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">Clarity</text>
<path d="M 85 -84 L 80 -84" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-77.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">0</text>
<path d="M 85 -122 L 445 -122" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 85 -122 L 80 -122" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-115.08" textLength="34.72" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">2000</text>
<path d="M 85 -160 L 445 -160" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 85 -160 L 80 -160" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-153.08" textLength="34.66" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">4000</text>
<path d="M 85 -198 L 445 -198" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 85 -198 L 80 -198" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-191.08" textLength="34.72" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">6000</text>
<path d="M 85 -236 L 445 -236" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 85 -236 L 80 -236" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-229.08" textLength="34.72" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">8000</text>
<path d="M 85 -274 L 445 -274" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 85 -274 L 80 -274" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-267.08" textLength="42.26" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">10000</text>
<path d="M 85 -312 L 445 -312" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 85 -312 L 80 -312" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-305.08" textLength="42.29" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">12000</text>
<path d="M 85 -350 L 445 -350" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 85 -350 L 80 -350" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="76" y="-343.08" textLength="42.22" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">14000</text>
<path d="M 85 -84 L 85 -350" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="17.22" y="-210.08" transform="rotate(-90 17.22 -217)" textLength="46.75" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">Count</text>
<path d="M 89.5 -84 L 125.5 -84 L 125.5 -98.08 L 89.5 -98.08 Z" fill="#e8c653"/>
<path d="M 134.5 -84 L 170.5 -84 L 170.5 -258.69 L 134.5 -258.69 Z" fill="#b9ce61"/>
<path d="M 179.5 -84 L 215.5 -84 L 215.5 -332.23 L 179.5 -332.23 Z" fill="#85c889"/>
<path d="M 224.5 -84 L 260.5 -84 L 260.5 -316.9 L 224.5 -316.9 Z" fill="#51b6a6"/>
<path d="M 269.5 -84 L 305.5 -84 L 305.5 -239.25 L 269.5 -239.25 Z" fill="#2899b0"/>
<path d="M 314.5 -84 L 350.5 -84 L 350.5 -180.25 L 314.5 -180.25 Z" fill="#2475a5"/>
<path d="M 359.5 -84 L 395.5 -84 L 395.5 -153.45 L 359.5 -153.45 Z" fill="#315291"/>
<path d="M 404.5 -84 L 440.5 -84 L 440.5 -118.01 L 404.5 -118.01 Z" fill="#30296e"/>
<text x="515" y="-376.35" textLength="183.6" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">B    Count as radius</text>
<circle cx="658" cy="-199" r="40" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<circle cx="658" cy="-199" r="80" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<circle cx="658" cy="-199" r="120" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 658 -206.41 A 7.41 7.41 0 0 1 663.24 -204.24 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#e8c653"/>
<text x="716.93" y="-334.36" textLength="13.9" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">I1</text>
<path d="M 723.01 -264.01 A 91.94 91.94 0 0 1 749.94 -199 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#b9ce61"/>
<text x="800.28" y="-251.01" textLength="23.92" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">SI2</text>
<path d="M 788.65 -199 A 130.65 130.65 0 0 1 750.38 -106.62 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#85c889"/>
<text x="800.28" y="-133.15" textLength="22.78" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">SI1</text>
<path d="M 744.68 -112.32 A 122.58 122.58 0 0 1 658 -76.42 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#51b6a6"/>
<text x="716.93" y="-49.8" textLength="28.88" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VS2</text>
<path d="M 658 -117.29 A 81.71 81.71 0 0 1 600.22 -141.22 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#2899b0"/>
<text x="599.07" y="-49.8" textLength="27.74" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VS1</text>
<path d="M 622.18 -163.18 A 50.66 50.66 0 0 1 607.34 -199 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#2475a5"/>
<text x="515.72" y="-133.15" textLength="40.18" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VVS2</text>
<path d="M 621.45 -199 A 36.55 36.55 0 0 1 632.16 -224.84 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#315291"/>
<text x="515.72" y="-251.01" textLength="39.04" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">VVS1</text>
<path d="M 645.34 -211.66 A 17.9 17.9 0 0 1 658 -216.9 L 658 -199 A 0 0 0 0 0 658 -199 Z" fill="#30296e"/>
<text x="599.07" y="-334.36" textLength="16.29" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">IF</text>
<rect x="847" y="-319" width="16" height="16" rx="0" fill="#e8c653"/>
<text x="871" y="-304.08" textLength="51.07" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">I1   741</text>
<rect x="847" y="-287" width="16" height="16" rx="0" fill="#b9ce61"/>
<text x="871" y="-272.08" textLength="70.1" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">SI2   9194</text>
<rect x="847" y="-255" width="16" height="16" rx="0" fill="#85c889"/>
<text x="871" y="-240.08" textLength="77.54" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">SI1   13065</text>
<rect x="847" y="-223" width="16" height="16" rx="0" fill="#51b6a6"/>
<text x="871" y="-208.08" textLength="83.7" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">VS2   12258</text>
<rect x="847" y="-191" width="16" height="16" rx="0" fill="#2899b0"/>
<text x="871" y="-176.08" textLength="72.54" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">VS1   8171</text>
<rect x="847" y="-159" width="16" height="16" rx="0" fill="#2475a5"/>
<text x="871" y="-144.08" textLength="87.39" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">VVS2   5066</text>
<rect x="847" y="-127" width="16" height="16" rx="0" fill="#315291"/>
<text x="871" y="-112.08" textLength="86.26" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">VVS1   3655</text>
<rect x="847" y="-95" width="16" height="16" rx="0" fill="#30296e"/>
<text x="871" y="-80.08" textLength="62.26" lengthAdjust="spacing" white-space="pre" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="start">IF   1790</text>
</svg>
<!-- /fig -->

## 四条接近的回归线

[Anscombe 四组数据](panels/anscombe.tsv)取自 R 的 `datasets::anscombe`。每组 11 对观测，组内单独拟合。四条直线的截距在 3.000 和 3.003 之间，斜率都接近 0.5。图 II 的点呈弧形。图 III 右上方有一个点落在 (13, 12.74)，图 IV 有十个点的横坐标同为 8。

四图共用两根轴的范围和刻度。每列最下面的图显示横轴文字，每行第一幅显示纵轴文字。每条拟合线都取横坐标 3 和 19 两处的预测值，便于比较斜率。图 I 至 III 在 14 以右的直线已经超出观测范围。

<!-- data anscombe -->
```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(810,580,16) as @t;
page @t:page;
draw @t:background;
options(min=3,max=20,ticks=[4,8,12,16,20],grid=true,title="x") as @x;
options(min=2,max=14,ticks=[2,5,8,11,14],grid=true,title="y") as @y;
@plot:facet:wrap(@anscombe,"series",[62,75],[785,523],2,[45,64]) as @cells;
each @cells as @c {
    @plot:stat:linear(map(@c:rows,r=>@r:x),map(@c:rows,r=>@r:y)) as @m;
    draw text([first(@c:a),last(@c:b)+26],@c:key,style=@t:heading,anchor="west");
    draw @plot:facet:shared(@c,@x,@y) | with(style=@t:chart)
        | line(x=[3,19],y=map([3,19],v=>@m:intercept+@m:slope*@v),style=@t:line)
        | scatter(data=@c:rows,x="x",y="y",style=@t:point,r=5,stroke=@t:bg);
}
```

<!-- fig anscombe -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -580 810 580" width="810" height="580">
<rect x="0" y="-580" width="810" height="580" rx="0" fill="#ffffff"/>
<text x="62" y="-540.35" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">I</text>
<path d="M 81.94 -331 L 81.94 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 81.94 -331 L 81.94 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 161.71 -331 L 161.71 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 161.71 -331 L 161.71 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 241.47 -331 L 241.47 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 241.47 -331 L 241.47 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 321.24 -331 L 321.24 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 321.24 -331 L 321.24 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 401 -331 L 401 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 401 -331 L 401 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 62 -331 L 401 -331" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 62 -331 L 57 -331" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-324.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">2</text>
<path d="M 62 -379 L 401 -379" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -379 L 57 -379" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-372.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">5</text>
<path d="M 62 -427 L 401 -427" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -427 L 57 -427" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-420.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">8</text>
<path d="M 62 -475 L 401 -475" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -475 L 57 -475" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-468.08" textLength="15.14" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">11</text>
<path d="M 62 -523 L 401 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -523 L 57 -523" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-516.08" textLength="16.21" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">14</text>
<path d="M 62 -331 L 62 -523" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="20.3" y="-420.08" transform="rotate(-90 20.3 -427)" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">y</text>
<path d="M 62 -371.01 L 381.06 -499.03" fill="none" stroke="#006d77" stroke-width="2.29" stroke-miterlimit="10"/>
<circle cx="201.59" cy="-427.64" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="161.71" cy="-410.2" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="261.41" cy="-420.28" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="181.65" cy="-439.96" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="221.53" cy="-432.28" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="281.35" cy="-458.36" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="121.82" cy="-414.84" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="81.94" cy="-367.16" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="241.47" cy="-472.44" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="141.76" cy="-376.12" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="101.88" cy="-389.88" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<text x="446" y="-540.35" textLength="15.84" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">II</text>
<path d="M 465.94 -331 L 465.94 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 465.94 -331 L 465.94 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 545.71 -331 L 545.71 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 545.71 -331 L 545.71 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 625.47 -331 L 625.47 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 625.47 -331 L 625.47 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 705.24 -331 L 705.24 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 705.24 -331 L 705.24 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 785 -331 L 785 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 785 -331 L 785 -326" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -331 L 785 -331" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -331 L 441 -331" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -379 L 785 -379" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -379 L 441 -379" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -427 L 785 -427" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -427 L 441 -427" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -475 L 785 -475" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -475 L 441 -475" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -523 L 785 -523" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -523 L 441 -523" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -331 L 446 -523" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -371.01 L 765.06 -499.01" fill="none" stroke="#006d77" stroke-width="2.29" stroke-miterlimit="10"/>
<circle cx="585.59" cy="-445.24" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-429.24" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="645.41" cy="-438.84" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="565.65" cy="-439.32" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="605.53" cy="-447.16" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="665.35" cy="-428.6" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="505.82" cy="-397.08" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="465.94" cy="-348.6" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="625.47" cy="-445.08" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="525.76" cy="-415.16" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="485.88" cy="-374.84" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<text x="62" y="-284.35" textLength="23.76" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">III</text>
<path d="M 81.94 -75 L 81.94 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 81.94 -75 L 81.94 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="81.94" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">4</text>
<path d="M 161.71 -75 L 161.71 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 161.71 -75 L 161.71 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="161.71" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">8</text>
<path d="M 241.47 -75 L 241.47 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 241.47 -75 L 241.47 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="241.47" y="-47.58" textLength="16.27" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">12</text>
<path d="M 321.24 -75 L 321.24 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 321.24 -75 L 321.24 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="321.24" y="-47.58" textLength="16.27" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">16</text>
<path d="M 401 -75 L 401 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 401 -75 L 401 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="401" y="-47.58" textLength="17.38" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">20</text>
<path d="M 62 -75 L 401 -75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="231.5" y="-19.59" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">x</text>
<path d="M 62 -75 L 57 -75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-68.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">2</text>
<path d="M 62 -123 L 401 -123" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -123 L 57 -123" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-116.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">5</text>
<path d="M 62 -171 L 401 -171" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -171 L 57 -171" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-164.08" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">8</text>
<path d="M 62 -219 L 401 -219" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -219 L 57 -219" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-212.08" textLength="15.14" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">11</text>
<path d="M 62 -267 L 401 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 62 -267 L 57 -267" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="53" y="-260.08" textLength="16.21" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="end">14</text>
<path d="M 62 -75 L 62 -267" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="20.3" y="-164.08" transform="rotate(-90 20.3 -171)" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">y</text>
<path d="M 62 -115.03 L 381.06 -242.96" fill="none" stroke="#006d77" stroke-width="2.29" stroke-miterlimit="10"/>
<circle cx="201.59" cy="-162.36" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="161.71" cy="-151.32" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="261.41" cy="-246.84" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="181.65" cy="-156.76" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="221.53" cy="-167.96" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="281.35" cy="-184.44" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="121.82" cy="-140.28" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="81.94" cy="-129.24" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="241.47" cy="-173.4" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="141.76" cy="-145.72" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="101.88" cy="-134.68" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<text x="446" y="-284.35" textLength="22.04" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="20" fill="#182838" text-anchor="start">IV</text>
<path d="M 465.94 -75 L 465.94 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 465.94 -75 L 465.94 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="465.94" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">4</text>
<path d="M 545.71 -75 L 545.71 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 545.71 -75 L 545.71 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="545.71" y="-47.58" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">8</text>
<path d="M 625.47 -75 L 625.47 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 625.47 -75 L 625.47 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="625.47" y="-47.58" textLength="16.27" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">12</text>
<path d="M 705.24 -75 L 705.24 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 705.24 -75 L 705.24 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="705.24" y="-47.58" textLength="16.27" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">16</text>
<path d="M 785 -75 L 785 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 785 -75 L 785 -70" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="785" y="-47.58" textLength="17.38" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">20</text>
<path d="M 446 -75 L 785 -75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<text x="615.5" y="-19.59" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="16" fill="#182838" text-anchor="middle">x</text>
<path d="M 446 -75 L 441 -75" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -123 L 785 -123" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -123 L 441 -123" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -171 L 785 -171" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -171 L 441 -171" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -219 L 785 -219" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -219 L 441 -219" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -267 L 785 -267" fill="none" stroke="#d5dfe5" stroke-width="0.89" stroke-miterlimit="10"/>
<path d="M 446 -267 L 441 -267" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -75 L 446 -267" fill="none" stroke="#182838" stroke-width="1.23" stroke-miterlimit="10"/>
<path d="M 446 -115.02 L 765.06 -243" fill="none" stroke="#006d77" stroke-width="2.29" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-148.28" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-135.16" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-166.36" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-184.44" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-178.52" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-155.64" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-127" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="765.06" cy="-243" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-131.96" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-169.56" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="545.71" cy="-153.24" r="5" fill="#b54321" stroke="#ffffff" stroke-width="1" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

## 六个地点共用一份年份图例

[大麦试验](line/barley.tsv)在每个地点、每个品种、每年各有一行，共 120 行。先给十个品种各定一个纵坐标，再按地点分面。每个面板沿用全表的品种次序。两个年份的样本分别用空心圆和实心圆表示。它们也用作右边的图例样本。

Morris 在第一行右侧。这个地点的十个实心圆都在相应的空心圆右边，1932 年平均产量为 41.51，1931 年为 29.29。其余五个地点的平均产量变化方向相反。这里保留[原表的年份](line.md#六个地点的两年产量)。

<!-- data line/barley -->
```hxs
import("plot.hxs") as @plot;
@plot:theme:paper(1070,760,15) as @t;
page @t:page;
draw @t:background;
unique(map(@barley,r=>@r:variety)) as @names;
zip_strict(reverse(@names),range(0,count(@names))) as @index;
map(@barley,r=>[["site",@r:site],["year",str(@r:year)],
    ["x",@r:yield],["y",lookup(@index,@r:variety)]]) as @rows;
options(min=10,max=70,ticks=[10,25,40,55,70],grid=true,title="Yield") as @x;
options(min=-0.5,max=count(@names)-0.5,grid=true,
    ticks=map(@index,([name,i])=>[@i,@name])) as @y;
group([circle([0,0],5,stroke=@t:accent,width=2,fill=@t:bg)]) as @open;
group([circle([0,0],3.5,fill=@t:warm,stroke="none")]) as @closed;
map([["1931",@open],["1932",@closed]],([year,dot])=>
    [["key",@year],["sample",@dot],["legend",@year]]) as @styles;
@plot:facet:wrap(@rows,"site",[152,75],[935,700],3,[36,65]) as @cells;
each @cells as @c {
    draw text([first(@c:a),last(@c:b)+28],@c:key,style=@t:heading,anchor="west");
    map(@plot:data:split(@c:rows,@styles,"year"),part=>["scatter",
        options(data=@part:rows,x="x",y="y",mark=@part:style:sample)]) as @layers;
    draw concat(@plot:facet:shared(@c,@x,@y) | with(style=@t:chart),[["items",@layers]]);
}
draw @plot:scale:legend(map(@rows,r=>@r:year),@styles,@t:label) | with(at=[975,681]);
```

<!-- fig barley-sites -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -760 1070 760" width="1070" height="760">
<rect x="0" y="-760" width="1070" height="760" rx="0" fill="#ffffff"/>
<text x="152" y="-719.89" textLength="146.27" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="18.75" fill="#182838" text-anchor="start">University Farm</text>
<path d="M 152 -420 L 152 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 211.25 -420 L 211.25 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 211.25 -420 L 211.25 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 270.5 -420 L 270.5 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 270.5 -420 L 270.5 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 329.75 -420 L 329.75 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 329.75 -420 L 329.75 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 389 -420 L 389 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 389 -420 L 389 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 152 -420 L 389 -420" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 152 -434 L 389 -434" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -434 L 147 -434" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-427.51" textLength="124.92" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Wisconsin No. 38</text>
<path d="M 152 -462 L 389 -462" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -462 L 147 -462" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-455.51" textLength="53.58" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">No. 475</text>
<path d="M 152 -490 L 389 -490" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -490 L 147 -490" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-483.51" textLength="63.1" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Peatland</text>
<path d="M 152 -518 L 389 -518" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -518 L 147 -518" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-511.51" textLength="53.75" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">No. 462</text>
<path d="M 152 -546 L 389 -546" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -546 L 147 -546" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-539.51" textLength="53.58" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">No. 457</text>
<path d="M 152 -574 L 389 -574" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -574 L 147 -574" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-567.51" textLength="38.65" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Trebi</text>
<path d="M 152 -602 L 389 -602" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -602 L 147 -602" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-595.51" textLength="44.96" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Velvet</text>
<path d="M 152 -630 L 389 -630" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -630 L 147 -630" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-623.51" textLength="63.59" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Svansota</text>
<path d="M 152 -658 L 389 -658" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -658 L 147 -658" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-651.51" textLength="58.69" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Glabron</text>
<path d="M 152 -686 L 389 -686" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -686 L 147 -686" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-679.51" textLength="79.53" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Manchuria</text>
<path d="M 152 -420 L 152 -700" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<circle cx="219.15" cy="-686" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="282.61" cy="-658" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="251.28" cy="-630" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="270.11" cy="-602" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="256.94" cy="-574" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="283.4" cy="-546" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="257.07" cy="-518" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="241.93" cy="-490" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="209.93" cy="-462" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="267.73" cy="-434" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="218.76" cy="-686" r="3.5" fill="#b54321"/>
<circle cx="257.86" cy="-658" r="3.5" fill="#b54321"/>
<circle cx="220.86" cy="-630" r="3.5" fill="#b54321"/>
<circle cx="218.36" cy="-602" r="3.5" fill="#b54321"/>
<circle cx="227.31" cy="-574" r="3.5" fill="#b54321"/>
<circle cx="216.91" cy="-546" r="3.5" fill="#b54321"/>
<circle cx="213.49" cy="-518" r="3.5" fill="#b54321"/>
<circle cx="223.36" cy="-490" r="3.5" fill="#b54321"/>
<circle cx="231" cy="-462" r="3.5" fill="#b54321"/>
<circle cx="262.6" cy="-434" r="3.5" fill="#b54321"/>
<text x="425" y="-719.89" textLength="68.55" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="18.75" fill="#182838" text-anchor="start">Waseca</text>
<path d="M 425 -420 L 425 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 484.25 -420 L 484.25 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 484.25 -420 L 484.25 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 543.5 -420 L 543.5 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 543.5 -420 L 543.5 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 602.75 -420 L 602.75 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 602.75 -420 L 602.75 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 662 -420 L 662 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 662 -420 L 662 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -420 L 662 -420" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -434 L 662 -434" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -434 L 420 -434" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -462 L 662 -462" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -462 L 420 -462" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -490 L 662 -490" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -490 L 420 -490" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -518 L 662 -518" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -518 L 420 -518" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -546 L 662 -546" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -546 L 420 -546" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -574 L 662 -574" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -574 L 420 -574" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -602 L 662 -602" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -602 L 420 -602" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -630 L 662 -630" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -630 L 420 -630" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -658 L 662 -658" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -658 L 420 -658" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -686 L 662 -686" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -686 L 420 -686" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -420 L 425 -700" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<circle cx="578.52" cy="-686" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="603.54" cy="-658" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="572.47" cy="-630" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="583.92" cy="-602" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="637.64" cy="-574" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="614.99" cy="-546" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="645.28" cy="-518" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="577.34" cy="-490" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="570.23" cy="-462" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="617.76" cy="-434" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="517.69" cy="-686" r="3.5" fill="#b54321"/>
<circle cx="534.55" cy="-658" r="3.5" fill="#b54321"/>
<circle cx="537.58" cy="-630" r="3.5" fill="#b54321"/>
<circle cx="533.23" cy="-602" r="3.5" fill="#b54321"/>
<circle cx="579.97" cy="-574" r="3.5" fill="#b54321"/>
<circle cx="552.19" cy="-546" r="3.5" fill="#b54321"/>
<circle cx="562.07" cy="-518" r="3.5" fill="#b54321"/>
<circle cx="527.83" cy="-490" r="3.5" fill="#b54321"/>
<circle cx="548.5" cy="-462" r="3.5" fill="#b54321"/>
<circle cx="615.26" cy="-434" r="3.5" fill="#b54321"/>
<text x="698" y="-719.89" textLength="60.56" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="18.75" fill="#182838" text-anchor="start">Morris</text>
<path d="M 698 -420 L 698 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 757.25 -420 L 757.25 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 757.25 -420 L 757.25 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 816.5 -420 L 816.5 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 816.5 -420 L 816.5 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 875.75 -420 L 875.75 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 875.75 -420 L 875.75 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 935 -420 L 935 -700" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 935 -420 L 935 -415" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -420 L 935 -420" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -434 L 935 -434" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -434 L 693 -434" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -462 L 935 -462" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -462 L 693 -462" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -490 L 935 -490" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -490 L 693 -490" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -518 L 935 -518" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -518 L 693 -518" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -546 L 935 -546" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -546 L 693 -546" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -574 L 935 -574" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -574 L 693 -574" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -602 L 935 -602" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -602 L 693 -602" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -630 L 935 -630" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -630 L 693 -630" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -658 L 935 -658" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -658 L 693 -658" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -686 L 935 -686" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -686 L 693 -686" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -420 L 698 -700" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<circle cx="766.86" cy="-686" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="772.13" cy="-658" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="760.28" cy="-630" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="761.73" cy="-602" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="831.38" cy="-574" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="771.86" cy="-546" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="778.45" cy="-518" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="776.47" cy="-490" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="747.77" cy="-462" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="774.89" cy="-434" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="794.25" cy="-686" r="3.5" fill="#b54321"/>
<circle cx="797.28" cy="-658" r="3.5" fill="#b54321"/>
<circle cx="796.88" cy="-630" r="3.5" fill="#b54321"/>
<circle cx="811.89" cy="-602" r="3.5" fill="#b54321"/>
<circle cx="842.7" cy="-574" r="3.5" fill="#b54321"/>
<circle cx="830.46" cy="-546" r="3.5" fill="#b54321"/>
<circle cx="844.15" cy="-518" r="3.5" fill="#b54321"/>
<circle cx="829.14" cy="-490" r="3.5" fill="#b54321"/>
<circle cx="833.22" cy="-462" r="3.5" fill="#b54321"/>
<circle cx="844.81" cy="-434" r="3.5" fill="#b54321"/>
<text x="152" y="-374.89" textLength="92.78" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="18.75" fill="#182838" text-anchor="start">Crookston</text>
<path d="M 152 -75 L 152 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="152" y="-48.74" textLength="15.22" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">10</text>
<path d="M 211.25 -75 L 211.25 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 211.25 -75 L 211.25 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="211.25" y="-48.74" textLength="16.32" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">25</text>
<path d="M 270.5 -75 L 270.5 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 270.5 -75 L 270.5 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="270.5" y="-48.74" textLength="16.23" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">40</text>
<path d="M 329.75 -75 L 329.75 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 329.75 -75 L 329.75 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="329.75" y="-48.74" textLength="16.32" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">55</text>
<path d="M 389 -75 L 389 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 389 -75 L 389 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="389" y="-48.74" textLength="16.12" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">70</text>
<path d="M 152 -75 L 389 -75" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="270.5" y="-22.18" textLength="37.29" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">Yield</text>
<path d="M 152 -89 L 389 -89" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -89 L 147 -89" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-82.51" textLength="124.92" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Wisconsin No. 38</text>
<path d="M 152 -117 L 389 -117" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -117 L 147 -117" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-110.51" textLength="53.58" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">No. 475</text>
<path d="M 152 -145 L 389 -145" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -145 L 147 -145" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-138.51" textLength="63.1" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Peatland</text>
<path d="M 152 -173 L 389 -173" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -173 L 147 -173" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-166.51" textLength="53.75" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">No. 462</text>
<path d="M 152 -201 L 389 -201" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -201 L 147 -201" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-194.51" textLength="53.58" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">No. 457</text>
<path d="M 152 -229 L 389 -229" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -229 L 147 -229" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-222.51" textLength="38.65" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Trebi</text>
<path d="M 152 -257 L 389 -257" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -257 L 147 -257" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-250.51" textLength="44.96" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Velvet</text>
<path d="M 152 -285 L 389 -285" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -285 L 147 -285" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-278.51" textLength="63.59" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Svansota</text>
<path d="M 152 -313 L 389 -313" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -313 L 147 -313" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-306.51" textLength="58.69" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Glabron</text>
<path d="M 152 -341 L 389 -341" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 152 -341 L 147 -341" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="143" y="-334.51" textLength="79.53" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="end">Manchuria</text>
<path d="M 152 -75 L 152 -355" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<circle cx="270.24" cy="-341" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="263.13" cy="-313" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="272.34" cy="-285" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="275.77" cy="-257" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="297.89" cy="-229" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="292.88" cy="-201" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="304.34" cy="-173" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="276.82" cy="-145" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="286.7" cy="-117" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="309.47" cy="-89" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="242.72" cy="-341" r="3.5" fill="#b54321"/>
<circle cx="215.86" cy="-313" r="3.5" fill="#b54321"/>
<circle cx="194" cy="-285" r="3.5" fill="#b54321"/>
<circle cx="239.16" cy="-257" r="3.5" fill="#b54321"/>
<circle cx="277.74" cy="-229" r="3.5" fill="#b54321"/>
<circle cx="248.12" cy="-201" r="3.5" fill="#b54321"/>
<circle cx="233.11" cy="-173" r="3.5" fill="#b54321"/>
<circle cx="212.17" cy="-145" r="3.5" fill="#b54321"/>
<circle cx="239.43" cy="-117" r="3.5" fill="#b54321"/>
<circle cx="254.3" cy="-89" r="3.5" fill="#b54321"/>
<text x="425" y="-374.89" textLength="122.42" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="18.75" fill="#182838" text-anchor="start">Grand Rapids</text>
<path d="M 425 -75 L 425 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="425" y="-48.74" textLength="15.22" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">10</text>
<path d="M 484.25 -75 L 484.25 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 484.25 -75 L 484.25 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="484.25" y="-48.74" textLength="16.32" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">25</text>
<path d="M 543.5 -75 L 543.5 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 543.5 -75 L 543.5 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="543.5" y="-48.74" textLength="16.23" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">40</text>
<path d="M 602.75 -75 L 602.75 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 602.75 -75 L 602.75 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="602.75" y="-48.74" textLength="16.32" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">55</text>
<path d="M 662 -75 L 662 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 662 -75 L 662 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="662" y="-48.74" textLength="16.12" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">70</text>
<path d="M 425 -75 L 662 -75" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="543.5" y="-22.18" textLength="37.29" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">Yield</text>
<path d="M 425 -89 L 662 -89" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -89 L 420 -89" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -117 L 662 -117" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -117 L 420 -117" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -145 L 662 -145" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -145 L 420 -145" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -173 L 662 -173" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -173 L 420 -173" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -201 L 662 -201" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -201 L 420 -201" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -229 L 662 -229" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -229 L 420 -229" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -257 L 662 -257" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -257 L 420 -257" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -285 L 662 -285" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -285 L 420 -285" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -313 L 662 -313" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -313 L 420 -313" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -341 L 662 -341" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 425 -341 L 420 -341" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 425 -75 L 425 -355" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<circle cx="515.72" cy="-341" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="500.58" cy="-313" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="502.68" cy="-285" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="476.48" cy="-257" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="503.08" cy="-229" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="512.56" cy="-201" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="483.99" cy="-173" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="522.57" cy="-145" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="463.32" cy="-117" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="521.64" cy="-89" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="472.93" cy="-341" r="3.5" fill="#b54321"/>
<circle cx="442.51" cy="-313" r="3.5" fill="#b54321"/>
<circle cx="451.2" cy="-285" r="3.5" fill="#b54321"/>
<circle cx="512.82" cy="-257" r="3.5" fill="#b54321"/>
<circle cx="467" cy="-229" r="3.5" fill="#b54321"/>
<circle cx="462.39" cy="-201" r="3.5" fill="#b54321"/>
<circle cx="464.11" cy="-173" r="3.5" fill="#b54321"/>
<circle cx="491.23" cy="-145" r="3.5" fill="#b54321"/>
<circle cx="445.67" cy="-117" r="3.5" fill="#b54321"/>
<circle cx="467.13" cy="-89" r="3.5" fill="#b54321"/>
<text x="698" y="-374.89" textLength="63.45" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="18.75" fill="#182838" text-anchor="start">Duluth</text>
<path d="M 698 -75 L 698 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="698" y="-48.74" textLength="15.22" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">10</text>
<path d="M 757.25 -75 L 757.25 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 757.25 -75 L 757.25 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="757.25" y="-48.74" textLength="16.32" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">25</text>
<path d="M 816.5 -75 L 816.5 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 816.5 -75 L 816.5 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="816.5" y="-48.74" textLength="16.23" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">40</text>
<path d="M 875.75 -75 L 875.75 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 875.75 -75 L 875.75 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="875.75" y="-48.74" textLength="16.32" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">55</text>
<path d="M 935 -75 L 935 -355" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 935 -75 L 935 -70" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="935" y="-48.74" textLength="16.12" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">70</text>
<path d="M 698 -75 L 935 -75" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<text x="816.5" y="-22.18" textLength="37.29" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="middle">Yield</text>
<path d="M 698 -89 L 935 -89" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -89 L 693 -89" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -117 L 935 -117" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -117 L 693 -117" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -145 L 935 -145" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -145 L 693 -145" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -173 L 935 -173" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -173 L 693 -173" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -201 L 935 -201" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -201 L 693 -201" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -229 L 935 -229" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -229 L 693 -229" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -257 L 935 -257" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -257 L 693 -257" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -285 L 935 -285" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -285 L 693 -285" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -313 L 935 -313" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -313 L 693 -313" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -341 L 935 -341" fill="none" stroke="#d5dfe5" stroke-width="0.83" stroke-miterlimit="10"/>
<path d="M 698 -341 L 693 -341" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<path d="M 698 -75 L 698 -355" fill="none" stroke="#182838" stroke-width="1.15" stroke-miterlimit="10"/>
<circle cx="772.92" cy="-341" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="775.68" cy="-313" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="760.02" cy="-285" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="762.39" cy="-257" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="792.54" cy="-229" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="791.22" cy="-201" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="769.49" cy="-173" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="784.9" cy="-145" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="789.11" cy="-117" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="783.32" cy="-89" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<circle cx="747.64" cy="-341" r="3.5" fill="#b54321"/>
<circle cx="760.67" cy="-313" r="3.5" fill="#b54321"/>
<circle cx="746.32" cy="-285" r="3.5" fill="#b54321"/>
<circle cx="747.24" cy="-257" r="3.5" fill="#b54321"/>
<circle cx="779.37" cy="-229" r="3.5" fill="#b54321"/>
<circle cx="748.16" cy="-201" r="3.5" fill="#b54321"/>
<circle cx="747.38" cy="-173" r="3.5" fill="#b54321"/>
<circle cx="782.4" cy="-145" r="3.5" fill="#b54321"/>
<circle cx="766.6" cy="-117" r="3.5" fill="#b54321"/>
<circle cx="774.37" cy="-89" r="3.5" fill="#b54321"/>
<circle cx="975" cy="-681" r="5" fill="#ffffff" stroke="#006d77" stroke-width="2" stroke-miterlimit="10"/>
<text x="991" y="-674.51" textLength="30.54" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="start">1931</text>
<circle cx="975" cy="-651" r="3.5" fill="#b54321"/>
<text x="991" y="-644.51" textLength="31.6" lengthAdjust="spacing" font-family="Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif" font-size="15" fill="#182838" text-anchor="start">1932</text>
</svg>
<!-- /fig -->

## 给刻度文字留出列间距

两幅图的绘图区都是 180 × 92。右图的纵轴改用较长的分组名。
把两幅图的左下角都定在各自的原点，交给 [`group(columns=2)`](../spec/groups.md#按行列排版)
在第一幅图最右边与第二幅图最左边之间留出 12 个逻辑像素。

```hxs
options(min=0,max=2,ticks=[0,1,2]) as @axis;
options(min=0,max=2,ticks=[[0,"Experimental"],[1,"Reference"],[2,"Control"]]) as @labels;
(y => chart([0,0],[180,92], x_axis=@axis, y_axis=@y)
    | scatter(x=[0,1,2],y=[0,1,2],r=4,fill="accent")) as @panel;
draw group(columns=2,gap=12) {
    draw group(name="left") { draw @panel(@axis); }
    draw group(name="right") { draw @panel(@labels); }
}
each ["left","right"] as @panel_name {
    draw rect(@panel_name, fit=true, stroke="warm", dash=[4,3], width=0.6);
}
page options(bbox=[
    offset(anchor("ink","south_west"),[-4,-4]),
    offset(anchor("ink","north_east"),[4,4])
]);
```

<!-- fig measured-panels -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-19.03 -102.9 476.37 129.4" width="476.373" height="129.40001">
<path d="M 0 -0 L 0 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="0" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 90 -0 L 90 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="90" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 180 -0 L 180 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="180" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 0 -0 L 180 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 0 -0 L -5 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="4.4" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">0</text>
<path d="M 0 -46 L -5 -46" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-41.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">1</text>
<path d="M 0 -92 L -5 -92" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="-9" y="-87.6" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">2</text>
<path d="M 0 -0 L 0 -92" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="0" cy="-0" r="4" fill="#73d9ff"/>
<circle cx="90" cy="-46" r="4" fill="#73d9ff"/>
<circle cx="180" cy="-92" r="4" fill="#73d9ff"/>
<path d="M 269.04 -0 L 269.04 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="269.04" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">0</text>
<path d="M 359.04 -0 L 359.04 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="359.04" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">1</text>
<path d="M 449.04 -0 L 449.04 5" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="449.04" y="20" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="middle">2</text>
<path d="M 269.04 -0 L 449.04 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<path d="M 269.04 -0 L 264.04 -0" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="260.04" y="4.4" textLength="64.04" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Experimental</text>
<path d="M 269.04 -46 L 264.04 -46" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="260.04" y="-41.6" textLength="48.26" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Reference</text>
<path d="M 269.04 -92 L 264.04 -92" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<text x="260.04" y="-87.6" textLength="36.28" lengthAdjust="spacing" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="11" fill="#f2f7ff" text-anchor="end">Control</text>
<path d="M 269.04 -0 L 269.04 -92" fill="none" stroke="#f2f7ff" stroke-width="1" stroke-miterlimit="10"/>
<circle cx="269.04" cy="-0" r="4" fill="#73d9ff"/>
<circle cx="359.04" cy="-46" r="4" fill="#73d9ff"/>
<circle cx="449.04" cy="-92" r="4" fill="#73d9ff"/>
<rect x="-14.73" y="-98.6" width="198.73" height="120.8" rx="0" fill="none" stroke="#ffb861" stroke-width="0.6" stroke-dasharray="4 3" stroke-miterlimit="10"/>
<rect x="196" y="-98.6" width="257.04" height="120.8" rx="0" fill="none" stroke="#ffb861" stroke-width="0.6" stroke-dasharray="4 3" stroke-miterlimit="10"/>
</svg>
<!-- /fig -->

虚线框在排版结束后才画，包住各自的坐标轴、刻度文字和散点。两处纵坐标为 0 的刻度在同一高度，
`Experimental` 左端与左图最右侧的标记之间仍有空白。把这个词换短，右图向左移，两个绘图区的宽度不变。
最后读取[当前画框](../spec/painting.md#读取当前画框)，给四周各留 4 个逻辑像素，容纳浏览器字体较高的刻度文字。
要求整张图宽度固定时，用前几例的 `@plot:facet:grid` 或 `@plot:facet:wrap` 先分配绘图区。

## 复算输入和读数

在仓库根目录用 R 运行以下代码。第二段使用 `ref/ggplot2-4.0.5/data/diamonds.rda`，只在重新统计八个频数时需要。图稿运行时只读页面列出的 TSV 和内嵌频数。

```r
d <- head(read.delim("docs/charts/heatmap/diamonds.tsv"), 1000)
m <- lm(log10(price) ~ log10(carat), data = d)
coef(m)
10^predict(m, data.frame(carat = range(d$carat)))

load("ref/ggplot2-4.0.5/data/diamonds.rda")
table(diamonds$clarity)

a <- do.call(rbind, lapply(1:4, function(i)
    data.frame(series = as.character(as.roman(i)), x = anscombe[[i]], y = anscombe[[i+4]])))
dir.create("out", showWarnings = FALSE)
write.table(a, "out/anscombe.tsv", quote = FALSE, sep = "\t", row.names = FALSE)
by(a, a$series, function(g) coef(lm(y ~ x, g)))

b <- read.delim("docs/charts/line/barley.tsv")
with(b, tapply(yield, list(site, year), mean))
```

G2 5.4.9 的 `__tests__/data/anscombe.csv` 中，第一组第 10 行的纵坐标为 4.81。这里按 R 保留 4.82。两份数据的另外 43 对数值相同。原图页码、参考实现和本页的布局差别见[分层语法对照](../design/19-layered-graphics.md#论文图和分面复核)。
