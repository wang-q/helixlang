# 三维投影

## 透视下的立方体

六个面按向外的绕向列出顶点。旋转后只保留朝向读者的三个面。A 在三个面相交的顶点上方。

```hxs
group at=(80,80) {
  project mode=perspective view=(24,-30,0) cull
    face={p=(-40,-40,40) p=(40,-40,40) p=(40,40,40) p=(-40,40,40) fill=#92c5de}
    face={p=(40,-40,-40) p=(-40,-40,-40) p=(-40,40,-40) p=(40,40,-40) fill=#32628b}
    face={p=(40,-40,40) p=(40,-40,-40) p=(40,40,-40) p=(40,40,40) fill=#397ca6}
    face={p=(-40,-40,-40) p=(-40,-40,40) p=(-40,40,40) p=(-40,40,-40) fill=#32628b}
    face={p=(-40,40,40) p=(40,40,40) p=(40,40,-40) p=(-40,40,-40) fill=#c7e9ef}
    face={p=(-40,-40,-40) p=(40,-40,-40) p=(40,-40,40) p=(-40,-40,40) fill=#32628b}
    text={p=(40,46,40) text="A" color=#163653};
}
```

<!-- fig cube -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="20.11 -133.45 115 118.71" width="115.00236" height="118.70726">
<path d="M 20.11 -113.52 L 98.2 -97.8 L 135.11 -122.86 L 66.68 -133.45 Z" fill="#c7e9ef"/>
<path d="M 96.26 -14.74 L 130.24 -51.88 L 135.11 -122.86 L 98.2 -97.8 Z" fill="#397ca6"/>
<path d="M 25.82 -37.86 L 96.26 -14.74 L 98.2 -97.8 L 20.11 -113.52 Z" fill="#92c5de"/>
<text x="98.37" y="-104.84" font-family="Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif" font-size="12" fill="#163653" text-anchor="start">A</text>
</svg>
<!-- /fig -->
