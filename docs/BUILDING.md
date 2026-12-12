# 走进《替我回家》的后台

[游戏介绍](../README.md)　·　[在线试玩](https://benign.host/the-other-knock/)　·　[发行包](https://github.com/W-Mai/the-other-knock/releases/latest)

游戏、构建脚本和字库工具全部使用 crates.io 上的 [Mirui](https://crates.io/crates/mirui/0.61.2) 与 [MIRX](https://crates.io/crates/mirx/0.61.2) 0.61.2。主项目与字库工具各自提交了 Cargo.lock，检出仓库后可独立构建。

## Mirui 从哪里读起

- [入口和界面](../src/lib.rs) 通过 `#[compose]`、`ui!`、`style!`、`walk`、条件节点和 `#[event]` 组合保留式界面。键盘与点击共用结局选项。敲门刻度使用 `#[property]`、`animated!` 与弹簧动画。
- [反应式模型](../src/show.rs) 用 `#[model]` 和 `#[observe]` 暴露台词、场景和状态。动画系统从 `MonoClock` 取时，按 20 毫秒推进，保留不足一步的余数。`#[effects]` 在状态变更后交付音效。
- [规则](../src/house.rs) 和 [相片](../src/album.rs) 接收输入与离散时间步。家宴检测线段内部交点，床底判断过去的位移，裁缝间根据实际轨迹判断红影是否在圈内。
- [红线](../src/thread.rs) 使用 Mirui 的 `Fixed` 和环形缓冲区，存下最近 3.4 秒的脚步。读取 100 步前的位置即可得到两秒前的你。快速拖动时还会保留待走的拐点。
- [戏台](../src/stage.rs) 与[人偶](../src/ink.rs) 用 `#[component]`、`#[view]`、`watch`、`path!`、`PaintCtx` 和变换绘制。静态相纸和动态笔迹分层，帘幕单独控制转场。
- [资源打包](../build.rs) 将九张原画编码为带主图的 MIRX 文件并校验可读性。[资源加载](../src/plates.rs) 从嵌入字节建立纹理和字库。[配乐](../src/sound.rs) 用到 `AudioBank`、`Score`、`NoteEvent` 和逐音触发。
- [WebCanvas](../src/web.rs) 和 [SDL](../src/main.rs) 共用同一个安装函数。网页版加载器管理画布尺寸、焦点和可访问文字，游戏规则、界面和合成音都在 Rust 里。

## 网页与离线版

用 Rust 1.97.0、wasm-bindgen CLI 0.2.130 和 Python 3 构建。下列命令在仓库根目录执行。

```sh
rustup toolchain install 1.97.0 --profile minimal
rustup target add wasm32-unknown-unknown --toolchain 1.97.0
export RUSTUP_TOOLCHAIN=1.97.0
cargo install --locked wasm-bindgen-cli --version 0.2.130
cargo test --locked
./build.sh
python3 -m http.server 8080 --directory site
```

- 直接打开 `dist/替我回家.html` 即可离线玩。它包含游戏、原画、字库、音效程序与许可。
- 在线版入口在 `site/index.html`，开服后访问 [游戏](http://localhost:8080/) 或 [预告与画廊](http://localhost:8080/store/)。服务器只需提供静态文件。`site/payload` 下的版本化分块是压缩后的 Wasm。
- `python3 tools/offline.py site copy.html` 会检查每块的长度、哈希前缀和合并后的 Wasm 格式，再重建离线文件。用 `cmp copy.html dist/替我回家.html` 可验证两份文件一致。
- [页面源文件](../store/)只使用本地资源。线上域名可能另行注入 Cloudflare 访问统计。离线游戏不发送网络请求。

## 原生桌面版

[构建矩阵](../.github/workflows/desktop.yml) 列出了各平台完整依赖和验收命令。桌面包使用 SDL 2.32.10，三个打包脚本都把相应的动态库、操作指南和许可放入成品。资源已编入可执行文件。`--check` 会渲染首页、投递一次指针按下事件并检查敲门计数，`--software` 可选用软件渲染。

### macOS

安装 Xcode 命令行工具及 CMake，使用当前机器架构构建。发布版使用上游 SDL2 和临时签名。

```sh
./tools/sdl-release.sh
UPSTREAM_SDL=1 SDL2_HOME="$PWD/target/sdl/install" ./tools/mac.sh
dist/替我回家.app/Contents/MacOS/Knock --check
```

也可使用 Homebrew 的 SDL2-compat 和 SDL3。安装后设置 `SDL2_HOME`、`SDL3_HOME` 为它们的前缀，直接运行 `./tools/mac.sh`。

### Linux

需要 CMake、C/C++ 工具链、pkg-config 及图形、声音开发包。Ubuntu 的具体软件包见工作流中的安装步骤。

```sh
./tools/sdl-release.sh
SDL2_HOME="$PWD/target/sdl/install" ./tools/linux.sh
tar -xzf dist/The-Other-Knock-Linux-*.tar.gz -C dist
dist/The-Other-Knock-Linux-*/Play.sh --check
```

### Windows x64

使用 Visual Studio C++ 构建工具、Rust MSVC 工具链和 PowerShell 7。打包脚本下载并校验 SDL2 的 VC 发行包，编译并解压验证成品。

```powershell
pwsh -File ./tools/windows.ps1
```

## 验收与录制

[Mirui 集成测试](../tests/mirui.rs) 覆盖无窗口首帧、指针事件和 `#[preview]` 的 `SimTimeline`。[规则测试](../tests/story.rs) 包括隐藏结局，含剧透。

浏览器验收使用 Node.js、playwright-core 和 Chrome。默认使用 macOS 的 Google Chrome，也可将 `CHROME` 指向本机浏览器。录制需要 ffmpeg 和 ffprobe。

```sh
npm install --no-save --prefix .local playwright-core@1.65.2
export NODE_PATH="$PWD/.local/node_modules"
node tests/browser.cjs
node tests/viewport.cjs
GAME_URL=http://localhost:8080/ node tests/browser.cjs
STORE_URL=http://localhost:8080/store/ node tests/store.cjs
```

主测试仅接管测试窗口的动画时钟，靠实际输入走完四个结局。触屏测试使用实时计时。`PRESS_SHOTS=1 node tests/browser.cjs` 更新 `media` 的展示截图。`node tools/capture.cjs` 捕捉游戏画布和 Web Audio 输出，写入 `dist/替我回家-试玩.mp4`。确认录制后将它复制到 `media/trailer.mp4`，运行 `./tools/preview.sh` 生成 GitHub 内嵌的短动图。

### 修改文字与美术

已包含可直接使用的字库。添加新字后，使用 [Noto Serif SC 600](https://fonts.google.com/noto/specimen/Noto+Serif+SC) 的 TTF 或 EOT 文件重新烘焙。标题大字的字符表在[字库工具](../tools/type/src/main.rs)末尾。场景的来源与提示词见[原画记录](../assets/ART.md)。

```sh
cargo run --release --locked --manifest-path tools/type/Cargo.toml -- path/to/NotoSerifSC.ttf
```

## 发布流程

手动运行 [Desktop release candidates](../.github/workflows/desktop.yml) 得到五个经过启动验证的包。将验收完毕的 `site` 内容发布到 `gh-pages` 分支。手动运行 [Stage The Other Knock for release](../.github/workflows/stage.yml) 时提供桌面构建的运行编号和已测试 HTML 的 SHA-256。该流程核对桌面源码、取出实际游戏包、从 Pages 还原并验证离线版、汇总校验文件，只创建草稿。确认内容后再公开发布。

公开后可运行[下载验证](../.github/workflows/verify-downloads.yml)。输入版本标签和校验清单本身的 SHA-256。该检查无需登录就能从公开发行页下载全部文件，校验文件内容及归档格式，并检查当前版本的快捷下载链接。
