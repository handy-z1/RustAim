<div align="center">

<p><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ja.md">日本語</a> · <b>简体中文</b> · <a href="README.th.md">ไทย</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-on-dark.svg">
  <img src="docs/assets/logo-on-light.svg" alt="RustAim" width="340">
</picture>

<h3>准星自己画，叠在游戏画面上。</h3>

<p>可以逐像素画，可以用图层拼，也可以直接用一张图片。原生 Rust 编写，游戏时只占约 16 MB 内存，<br>不用注册账号，没有广告，也没有付费功能。</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/badge/download-latest-FF5A1F?style=for-the-badge" alt="下载最新版"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-000000?style=for-the-badge" alt="支持 Windows 10 和 11">
  <img src="https://img.shields.io/badge/price-free%20forever-000000?style=for-the-badge" alt="永久免费，没有付费版">
</p>
<p>
  <img src="https://img.shields.io/badge/made%20with-Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="用 Rust 编写">
  <img src="https://img.shields.io/badge/UI-GPUI-000000?style=flat-square" alt="界面基于 GPUI">
  <img src="https://img.shields.io/badge/no-Electron%20%C2%B7%20telemetry%20%C2%B7%20account-000000?style=flat-square" alt="不用 Electron，不收集数据，不要账号">
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-000000?style=flat-square" alt="许可证：MIT 或 Apache-2.0"></a>
</p>
<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/github/v/release/handy-z1/RustAim?style=flat-square&color=000000&label=version" alt="最新版本"></a>
  <a href="https://github.com/handy-z1/RustAim/releases"><img src="https://img.shields.io/github/downloads/handy-z1/RustAim/total?style=flat-square&color=000000" alt="下载次数"></a>
  <a href="https://github.com/handy-z1/RustAim/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/handy-z1/RustAim/ci.yml?branch=main&style=flat-square&label=build" alt="构建状态"></a>
  <a href="https://github.com/handy-z1/RustAim/stargazers"><img src="https://img.shields.io/github/stars/handy-z1/RustAim?style=flat-square&color=000000" alt="Star 数"></a>
</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><b>下载</b></a> ·
  <a href="#quick-start">快速上手</a> ·
  <a href="#features">功能</a> ·
  <a href="#anti-cheat">反作弊</a> ·
  <a href="#troubleshooting">故障排除</a> ·
  <a href="#faq">常见问题</a> ·
  <a href="#keyboard-shortcuts">快捷键</a> ·
  <a href="#config-file">配置文件</a> ·
  <a href="CHANGELOG.md">更新日志</a>
</p>

<p align="center">
  <b>RustAim — 适用于 Windows 的免费十字准星叠加层</b>
</p>

https://github.com/user-attachments/assets/36619864-6da1-434f-a55a-c218b66e3fdd

<img src="docs/screenshots/editor.png" alt="RustAim 编辑器：左边是预设，中间是放大网格上的像素准星，右边是实际大小的预览" width="100%">

<sub>逐像素画一个准星。右边一栏是它在六种背景上的实际大小。</sub>

<img src="docs/screenshots/drawing.gif" alt="在 RustAim 中逐像素绘制准星，带镜像和描边，角落里是放大的实际准星" width="420">

</div>

<a id="why-rustaim"></a>
## 为什么选 RustAim

<p align="center">游戏时占 <b>16 MB</b> 内存 · 占用单个 CPU 核心的 <b>0.001%</b> · <b>一个 12.8 MB 的 exe</b> · <b>51</b> 个现成准星</p>

<table>
<tr>
<td width="33%" valign="top"><b>一直免费</b><br>所有功能都免费。没有“Pro”版，没有试用期，预设不上锁，也没有广告。</td>
<td width="33%" valign="top"><b>数据留在你电脑上</b><br>没有服务器，没有云同步，不要账号，不收集数据。你的任何信息都不会离开你的电脑。</td>
<td width="33%" valign="top"><b>很轻</b><br>只在有变化时才重绘，所以玩游戏时几乎不占资源（<a href="docs/PERF.md">测量数据</a>）。</td>
</tr>
<tr>
<td width="33%" valign="top"><b>不碰游戏</b><br>它是叠在游戏上面的一个独立窗口，从不动游戏本身（<a href="#anti-cheat">它不会做的事</a>）。</td>
<td width="33%" valign="top"><b>想画什么都行</b><br>像素编辑器、由线条、圆和各种形状组成的图层，或者任意一张图片。粘贴 Valorant 或 CS2 的准星代码，就能从你游戏里的准星开始改。</td>
<td width="33%" valign="top"><b>开源，归你所有</b><br>MIT 或 Apache-2.0 许可。所有设置都在一个普通的 <code>config.toml</code> 里，备份、分享、手动改都行。</td>
</tr>
</table>

<a id="get-rustaim"></a>
## 下载安装

1. 从[最新发布页](https://github.com/handy-z1/RustAim/releases/latest)下载 `RustAim-setup-x.y.z.exe`。
2. 运行它。它只为你当前的用户安装，不需要管理员权限，并会加到开始菜单。也不用装任何运行库。
3. 第一次运行会打开编辑器。之后点托盘图标，或者再运行一次 RustAim，就能打开它。

要更新，运行新版本的安装程序即可。它会先关掉 RustAim，你的预设都会保留。

> [!NOTE]
> 安装程序还没有代码签名，所以第一次运行时 Windows SmartScreen 可能会弹出警告。点 **更多信息**（More info），再点 **仍要运行**（Run anyway）就行。想先校验下载的文件，请看[故障排除](#troubleshooting)。

> [!IMPORTANT]
> RustAim 从不挂钩（hook）游戏，所以在真正的*独占*全屏下它显示不出来。请把游戏设成**无边框**或**窗口化全屏**。

<a id="quick-start"></a>
## 快速上手

1. 点任务栏通知区域里的 RustAim 图标，打开编辑器。图标可能藏在 **^** 箭头里。
2. 在左边的列表里点一个预设，或者点 **+**，从 51 个现成准星里挑一个，或者自己画。你一边改，屏幕上的准星就一边变，RustAim 会自动保存。
3. 在游戏的视频设置里，把显示模式设成**无边框**或**窗口化全屏**。
4. 启动游戏。按 **Ctrl+Alt+F9** 显示或隐藏准星。

<a id="features"></a>
## 功能

**做一个准星**
- **逐像素画**：铅笔、橡皮、直线、矩形、椭圆、填充、取色器，还能镜像对称。
- **用图片**：选一个 PNG、JPG、GIF、WebP 或 BMP 文件，拖到编辑器里或者直接粘贴。RustAim 可以把图片旋转、去背景、改颜色，或者转成可以继续画的像素。
- **用图层拼**：1 到 12 条任意角度的线、外圈线、中心点、圆、描边，还有九种形状，从三角形、V 形到星形和爱心。大多数图层可以单独设颜色。
- **让它动起来**：旋转、脉动、淡入淡出或者循环变色，速度随意；开枪时还能让准星散开。
- **做成动画**：一帧一帧地画，或者选一个 GIF、动态 WebP 或动态 PNG，它就会在屏幕上播放。
- **带上你游戏里的准星**：在编辑器里任何地方按 Ctrl+V，就能导入 Valorant 或 CS2 的准星代码。
- **分享**：把任意准星复制成一段简短的 RustAim 代码，别人粘贴就能用；也可以存成透明 PNG。
- **放回游戏里**：复制成 Valorant 或 CS2 的准星代码。游戏显示不了的部分（比如圆），RustAim 会告诉你。
- **修复旧的 CS2 代码**：CS2 不再接受以 `CSGO-` 开头的代码。RustAim 可以把它转成 CS2 能用的代码。
- **从现成准星开始**：一共 51 个，其中有 RustAim 的标志、Rust 的齿轮和一只螃蟹。

**用起来像绘图软件的编辑器**
- 像素画布带标尺、网格、缩放和平移，还有图层列表和选中图层的属性面板。
- 在画布或列表上点一个图层，然后拖它的白色控制点，或者改它的属性。每次改动都会立刻显示在真实的准星上。
- 数字可以直接拖动，或者点一下再输入或滚动。按住 Ctrl 滚动滚轮可以改任何数字。按住 Shift 步长更大，拖动时按住 Alt 步长更小。双击恢复默认值。
- 准星会按实际大小显示在六种背景上，从纯黑到草地和天空都有。
- 对预设的所有操作都能撤销和重做；居中精确到像素，可以 1px 微调。
- 任何准星都能按像素放大 2 倍、3 倍或 4 倍，在 1440p 或 4K 显示器上也保持原样。

**玩游戏时**
- **每个游戏一个准星**：给某个游戏指定一个预设，切到这个游戏时 RustAim 会自动换上。也可以让准星在其他地方都隐藏。
- **每个游戏单独的位置**：有些游戏的瞄准点不在屏幕正中，可以只在这个游戏里移动准星。
- **开镜瞄准时**：可以隐藏准星、只在这时显示，或者换成另一个预设。支持右键、中键或侧键，按住或按一下切换都行（默认关闭）。
- **菜单里自动消失**：游戏显示鼠标指针时（比如在菜单、地图或背包里），准星可以自动隐藏（默认关闭）。
- **最多 100 个预设**：每个都带缩略图，可以拖动排序。用托盘图标或全局快捷键切换：下一个、上一个，或者给每个预设设一个快捷键。
- **任意显示器**：主显示器、指定的某一台，或者当前活动窗口所在的那台。
- **会自己恢复**：电脑睡眠醒来后、显示器插拔时、游戏又把自己置顶时，准星都会回来。
- **开机自启**：需要时再打开（默认关闭）。
- **给主播**：RustAim 可以为 OBS 保存一张透明的准星图片，让观众也能看到准星（默认关闭）。

<a id="anti-cheat"></a>
## 反作弊

RustAim 是一个独立程序，它在屏幕最上层画一个透明、鼠标可以点穿的窗口，从不动游戏本身。

| RustAim 从不 | 也就是说 |
|---|---|
| 向游戏注入代码 | 没有 DLL，也不挂钩 DirectX 或 Vulkan |
| 读写游戏内存 | 它从不打开游戏进程 |
| 发送输入 | 不模拟按键或点击 |
| 看你的屏幕 | 不做任何形式的截屏 |
| 使用内核驱动 | 它就是个普通应用 |

它用到的都是普通的 Windows 功能，任何桌面应用都能用：

- **快捷键**用的是 Windows 自带的 `RegisterHotKey`，不是键盘钩子。
- **当前在前台的游戏**来自窗口事件（`SetWinEventHook`，以进程外方式运行，不会往其他程序里加载任何东西）；游戏名来自 Windows 的运行程序列表，和任务管理器的做法一样。
- **鼠标按键**来自 Windows 的 Raw Input，它只能监听。只有当某个选项需要时（比如开镜时的行为，或者开枪时准星散开），RustAim 才会去读。
- **鼠标指针是否显示**，用于在游戏菜单里隐藏准星，来自屏幕阅读器也在用的那套窗口事件。只有打开这个选项时才会用到。

> [!WARNING]
> 没有哪个覆盖层软件能保证所有游戏都允许它。反作弊找的是修改或读取游戏的程序，RustAim 这两样都不做；但每个游戏、联赛和比赛对准星覆盖层都有自己的规定。在排位、联赛或比赛里用 RustAim 之前，请先查清楚。

<a id="troubleshooting"></a>
## 故障排除

<details>
<summary><b>Windows SmartScreen 或杀毒软件对 RustAim 报警。它安全吗？</b></summary>

RustAim 还没有代码签名，而 Windows 容易对下载的人还不多的新程序发出警告。在 SmartScreen 里点 **更多信息**（More info），再点 **仍要运行**（Run anyway）。

想确认你手上的文件就是 GitHub 构建出来的那个，在下载所在的文件夹里用 PowerShell 运行下面的命令，再把结果和发布说明里 **Download** 下的 SHA-256 对比：

```powershell
(Get-FileHash .\RustAim-setup-*.exe).Hash
```

如果你装了 [GitHub CLI](https://cli.github.com)，还可以验证安装程序确实是 GitHub 从本仓库构建的。这适用于 v0.6 及以后的版本。把文件名换成你下载的那个：

```powershell
gh attestation verify .\RustAim-setup-x.y.z.exe --repo handy-z1/RustAim
```

如果杀毒软件还是报毒，请[开一个 issue](https://github.com/handy-z1/RustAim/issues/new/choose) 并写上杀毒软件的名字，我们好去报告误报。你也可以[自己编译 RustAim](#build-it-yourself)。

</details>

<details>
<summary><b>游戏里看不到准星。</b></summary>

- 把游戏设成**无边框**或**窗口化全屏**。RustAim 在真正的独占全屏下显示不出来（[原因](#get-rustaim)）。
- 按一下 **Ctrl+Alt+F9**。这个键用来显示和隐藏准星，你可能不小心把它藏起来了。
- 如果打开了 **Only in these games**（只在这些游戏里显示），那这个游戏必须在 Settings 里的 Games 列表中。
- 如果你有多台显示器，在 Settings 页把 **Monitor** 设成游戏所在的那台。

</details>

<details>
<summary><b>在游戏里开镜或开枪时，准星没有反应。</b></summary>

如果游戏以管理员身份运行，Windows 不会把它的鼠标按键传给没有管理员权限的程序。这时 RustAim 也得以管理员身份运行。只在确实需要时这么做：有管理员权限的程序一旦出问题，能造成的破坏也更大。做法是：在开始菜单里右键点 RustAim，选择 **以管理员身份运行**。

</details>

<a id="faq"></a>
## 常见问题

<details>
<summary><b>它会让游戏变卡吗？</b></summary>

不会比任何小应用更卡。玩游戏时它最多占用单个 CPU 核心的 0.001%，因为只有在有变化时才会重绘。详见[性能](#performance)。

</details>

<details>
<summary><b>怎么分享准星，或者用别人的准星？</b></summary>

选中准星，在编辑器里按 **Ctrl+C**，就会复制一段简短的 `RustAim:` 代码。拿到代码的人在自己的编辑器里按 **Ctrl+V** 就行。Valorant 和 CS2 的代码也是这样粘贴。[准星画廊](crosshairs/README.md)里有其他玩家分享的代码。

</details>

<details>
<summary><b>怎么卸载？</b></summary>

1. 打开 Windows 的 **设置 > 应用 > 已安装的应用**（Windows 10 上是 **应用和功能**），找到 RustAim，选择 **卸载**。它会关掉 RustAim，并替你关掉 **Start with Windows**（开机自启）。
2. 预设会保留，方便你以后再用。如果连预设也不要了，删掉 `%APPDATA%\RustAim` 文件夹。

</details>

<a id="keyboard-shortcuts"></a>
## 快捷键

编辑器快捷键在编辑器位于前台时有效。热键在任何地方都有效，包括游戏里，可以在 Settings 页修改。

<details>
<summary><b>全部快捷键</b></summary>

| 编辑器中 | |
|---|---|
| 滚轮、+（或 =）和 - | 缩放 |
| 拖动空白处，或按住中键拖动 | 移动画布 |
| F、G | 缩放到刚好显示整个准星，显示或隐藏网格 |
| Ctrl+Z、Ctrl+Y 或 Ctrl+Shift+Z | 撤销、重做 |
| Ctrl+1 到 Ctrl+9 | 选择预设 |
| Ctrl+D、Ctrl+Del | 复制或删除预设 |
| Ctrl+C | 把准星复制成 RustAim 代码 |
| Ctrl+V | 导入 RustAim、Valorant 或 CS2 代码，或者使用复制的图片 |
| V、P、E | 选择、铅笔、橡皮 |
| L、R、O | 直线、矩形、椭圆。按住 Shift 时，直线锁定为水平、垂直或 45°，矩形变成正方形，椭圆变成正圆。 |
| B、I | 填充区域、取色 |
| 鼠标右键 | 选中绘图工具时用来擦除 |
| Esc | 回到选择工具 |
| 在数字上按 ↑、↓ | 改变数值，按住 Shift 每次改 10 |
| 在数字上按 Enter、Esc | 确认或取消刚输入的内容 |

| 默认全局快捷键 | |
|---|---|
| Ctrl+Alt+F9 | 显示或隐藏准星 |
| Ctrl+Alt+Right、Ctrl+Alt+Left | 下一个、上一个预设 |

</details>

<a id="config-file"></a>
## 配置文件

<details>
<summary><b><code>config.toml</code> 里的所有设置</b></summary>

编辑器会写入 `%APPDATA%\RustAim\config.toml`。你也可以手动改它：保存后准星立刻更新，而且 RustAim 会保留你写的注释。没写的设置都用默认值：

```toml
monitor = "primary"
only_in_games = true

[hotkeys]
toggle = "Ctrl+Alt+F9"

[[games]]
exe = "cs2.exe"
name = "Counter-Strike 2"
preset = 0

[[presets]]
name = "Classic"
color = "#00FF00"

[presets.lines]
length = 8
thickness = 2
gap = 4
```

想用别的配置文件，就带上 `--config` 启动 RustAim。每个配置文件都作为单独的 RustAim 运行，所以即使 RustAim 已经用你平时的文件在运行，也可以这样用：

```powershell
& "$env:LOCALAPPDATA\Programs\RustAim\RustAim.exe" --config D:\crosshairs\event.toml
```

文件写错了也不会丢预设。RustAim 会告诉你哪里有问题，能读的部分照常使用；在覆盖有错误的文件之前，它会先留一份备份，比如 `config.toml.bak`。问题也会写进配置文件旁边的 `rustaim.log`，这个日志只留在你电脑上。

预设编号从 0 开始数，所以第一个预设是 `0`，也就是 **Ctrl+1** 选中的那个。显示器编号从 1 开始，从左往右数。

| 设置 | 默认值 | 说明 |
|---|---|---|
| `active` | `0` | 当前使用的预设编号 |
| `monitor` | `"primary"` | `"primary"`、`"follow-foreground"`，或者显示器编号 |
| `only_in_games` | `false` | 在 `games` 列出的游戏以外隐藏准星 |
| `hide_with_pointer` | `false` | 鼠标指针显示时隐藏准星，比如在游戏菜单里 |
| `stream_picture` | `false` | 在配置文件旁边保存给 OBS 用的准星图片 `crosshair-for-obs.png` |
| `aiming.action` | `"nothing"` | 开镜时：`"hide"`（隐藏）、`"show"`（只在这时显示）或 `"switch"`（换成 `aiming.preset`） |
| `aiming.button`、`.toggle` | `"right"`、`false` | 还可以是 `"middle"`、`"back"` 和 `"forward"`。`toggle` 表示按一下切换，而不是按住 |
| `aiming.preset` | `"active"` | `"active"` 或预设编号 |
| `hotkeys.toggle`、`.next_preset`、`.prev_preset` | `"Ctrl+Alt+F9"`、`"Ctrl+Alt+Right"`、`"Ctrl+Alt+Left"` | 一个热键，写 `""` 表示不设 |

每个 `[[games]]` 条目代表一个游戏。

| 设置 | 默认值 | 说明 |
|---|---|---|
| `exe` | 无 | 文件名，比如 `"cs2.exe"` |
| `name` | 无 | 编辑器里显示的名字 |
| `preset` | `"active"` | `"active"` 或预设编号 |
| `aiming` | `true` | 这个游戏里是否启用 `aiming` |
| `offset_x`, `offset_y` | `0` | 在这个游戏里移动准星，叠加在预设自己的位置上 |

每个 `[[presets]]` 条目代表一个准星。尺寸单位是物理像素，颜色写成 `"#RRGGBB"` 或 `"#RRGGBBAA"`。

| 设置 | 默认值 | 说明 |
|---|---|---|
| `name` | `"Classic"` | |
| `hotkey` | `""` | 切换到这个预设的快捷键，比如 `"Ctrl+Alt+1"` |
| `color`、`opacity` | `"#00FF00"`、`1.0` | 不透明度从 0.0 到 1.0 |
| `scale` | `1` | 每个像素按 1 到 4 倍的宽高显示 |
| `offset_x`、`offset_y` | `0` | 离显示器中心的距离 |
| `lines.length`、`.thickness`、`.gap` | `8`、`2`、`4` | |
| `lines.top`、`.bottom`、`.left`、`.right` | `true` | 单独关掉某一条线 |
| `lines.count`、`.rotation` | `4`、`0` | 最多 12 条均匀分布的线，按角度旋转 |
| `outer.enabled`、`.length`、`.thickness`、`.gap` | `false`、`4`、`2`、`18` | 更外面的第二组线 |
| `dot.enabled`、`.size` | `false`、`2` | |
| `outline.enabled`、`.thickness`、`.color` | `true`、`1`、`"#000000"` | |
| `circle.enabled`、`.radius`、`.thickness` | `false`、`12`、`2` | |
| `shape.enabled`、`.figure` | `false`、`"triangle"` | 还有 `square`、`diamond`、`hexagon`、`star`、`heart`、`chevron`、`corners` 和 `arcs` |
| `shape.size`、`.thickness`、`.filled`、`.rotation` | `12`、`2`、`false`、`0` | |
| `outer.color`、`dot.color`、`circle.color`、`shape.color` | `"same"` | `"same"` 表示和准星同色，或者写一个颜色 |
| `image.enabled`、`.file`、`.size` | `false`、无、`48` | 配置文件旁边 `images` 文件夹里的一个文件，以及它长边的长度 |
| `image.rotation` | `0` | 按角度旋转图片 |
| `image.recolor`、`.remove_background` | `false` | |
| `motion.kind` | `"none"` | `"spin"` 和 `"pulse"` 让线条动，`"fade"` 和 `"rainbow"` 改变颜色 |
| `motion.speed`、`.reach` | `30`、`6` | 每分钟循环几次，以及脉动的幅度 |
| `spread.enabled`、`.reach` | `false`、`8` | 按住鼠标左键时让线条散开 |
| `drawing` | 空 | 由字母组成的 `rows`，每个字母是一个像素，代表 `colors` 里的一种颜色。`left` 和 `top` 指定从哪里开始画。 |
| `animation.speed` | `8` | 每秒帧数，1 到 60 |
| `animation.frames` | 空 | `drawing` 之后的各帧，写法和它一样。连第一帧在内最多 32 帧。 |

</details>

<a id="performance"></a>
## 性能

在 Windows 11、1920x1080、显示准星的情况下测得。详细数据见 [docs/PERF.md](docs/PERF.md)。

| | 玩游戏时 | 打开编辑器时 |
|---|---|---|
| CPU（占单个核心的比例） | 0.001% 或更低 | 1.7% |
| 内存（工作集） | 15.7 MB | 57 MB |
| 线程数 | 7 | 37 |

RustAim 就是一个 12.8 MB 的 exe。启动后约 30 毫秒准星就会出现，第一次启动约 0.2 秒。

<a id="build-it-yourself"></a>
## 自己编译

在 Windows 10 或 11（x64）上，安装最新稳定版 [Rust](https://rustup.rs)，以及带 **使用 C++ 的桌面开发**（Desktop development with C++）工作负载的 [Visual Studio 生成工具](https://visualstudio.microsoft.com/visual-cpp-build-tools/)，然后运行：

```sh
git clone https://github.com/handy-z1/RustAim
cd RustAim
cargo build --release
```

编译出来的程序是 `target\release\rustaim.exe`。

<a id="join-in"></a>
## 参与进来

- **分享你的准星**：发到[准星画廊](crosshairs/README.md)。
- **发现 bug 或者想要新功能？** [开一个 issue](https://github.com/handy-z1/RustAim/issues/new/choose)。[路线图](ROADMAP.md)里写了接下来的计划。
- **想一起开发？** 先看 [CONTRIBUTING.md](CONTRIBUTING.md)。
- **发现安全问题？** 请按 [SECURITY.md](SECURITY.md) 的方式报告，不要直接开 issue。

每个版本改了什么，都写在[更新日志](CHANGELOG.md)里。

<a id="license"></a>
## 许可证

你可以任选 [Apache License 2.0](LICENSE-APACHE) 或 [MIT 许可证](LICENSE-MIT)。`crates/gamecodes` 这个 crate 只用 MIT 许可，因为它包含来自 [csgo-sharecode](https://github.com/akiver/csgo-sharecode) 的代码（[NOTICE](crates/gamecodes/NOTICE)）。安装程序会在 `RustAim.exe` 旁边放一个 `THIRD-PARTY-NOTICES.txt`，列出了 exe 中所有组件的许可证。

现成准星里的“Rust”是 Rust 基金会的 Rust 标志的像素版，按 [Rust 商标政策](https://rustfoundation.org/policy/rust-trademark-policy/)所述，在 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) 许可下使用。RustAim 与 Rust 项目和 Rust 基金会没有关联，也未获得其认可。

---

<sub>本文译自[英文版 README](README.md)。两者不一致时，以英文版为准。</sub>
