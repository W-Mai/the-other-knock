# 《替我回家》原画和提示词

九张场景图由内置 ImageGen 为这个项目生成。人物均为虚构。全家福有两张底片，完好的版本由划花的版本修复而来。游戏根据玩家的动作选择底片，再用 Mirui 实时绘制手指划过的痕迹。

| 场景 | 原画 | 最终提示词 |
| --- | --- | --- |
| 门缝 | [knocker.png](art/knocker.png) | [knocker.txt](art/knocker.txt) |
| 玄关 | [threshold.png](art/threshold.png) | [threshold.txt](art/threshold.txt) |
| 家宴 | [supper.png](art/supper.png) | [supper.txt](art/supper.txt) |
| 床底 | [underbed.png](art/underbed.png) | [underbed.txt](art/underbed.txt) |
| 全家福，划花后 | [portrait.png](art/portrait.png) | [portrait.txt](art/portrait.txt) |
| 全家福，划花前 | [before.png](art/before.png) | [before.txt](art/before.txt)，输入图为 portrait.png |
| 裁缝间 | [seam.png](art/seam.png) | [seam.txt](art/seam.txt) |
| 认门 | [twins.png](art/twins.png) | [twins.txt](art/twins.txt) |
| 拥抱 | [embrace.png](art/embrace.png) | [embrace.txt](art/embrace.txt) |

[人偶及造型](../src/ink.rs)、[线结、手指、注视和划痕](../src/stage.rs) 都由 Mirui 的路径、变换和绘图命令生成。[图标](needle.svg) 是单独绘制的矢量图。[音效和乐谱](../src/sound.rs) 由 Mirui 在运行时合成。

正文和标题使用 [Noto Serif SC](https://fonts.google.com/noto/specimen/Noto+Serif+SC) 的 600 字重，按本作字符集烘焙为两个 MIRX 字库。[字体许可](fonts/OFL.txt) 和 [Mirui 许可](Mirui-LICENSE.txt) 随游戏提供。
