<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/micro-ue-logo-dark.svg" />
    <img src="docs/assets/micro-ue-logo.svg" alt="Micro UE — Rust Game Engine" width="440" />
  </picture>

  <h1>Micro UE — Steel Breakout</h1>
  <p><strong>Rust · WebAssembly · TypeScript · MIT License</strong></p>
  <p><strong>简体中文</strong> · <a href="README.en.md">English</a></p>
</div>

一个用 **Rust + WebAssembly + TypeScript** 从零实现的微型 2D 游戏引擎，以及用它制作的原创横版 run-and-gun 游戏 **Steel Breakout（钢铁突围）**。参考 Unreal 的 Scene / Actor / World / Pawn 思路，但不包含 Unreal 源码或任何商业游戏素材。

## 你能做什么

- 在世界大纲中选择、复制、删除 Actor，在右侧细节面板编辑类型、位置和尺寸。
- 连续绘制实体地形、单向平台、危险尖刺；撤销/重做编辑操作。
- 放置士兵、炮台、无人机、补给、检查点和双阶段 Boss。
- 保存到浏览器 localStorage，导入/导出场景 JSON，运行、暂停和重开。
- 下载独立 ZIP：包含场景、WASM 和全部前端资源，可部署到任意静态 HTTP 主机，不需要 Rust 服务端。
- 直接在 `player.html` 游玩内置任务。

## 游戏内容

220×18 格的工业关卡，包含深坑、尖刺、单向平台、武器与生命补给、中途检查点和最终撤离区。支持加速度移动、可变跳跃、土狼时间、跳跃缓冲、蹲下、向上瞄准、步枪与散射武器。敌人包括巡逻士兵、固定炮台、飞行无人机；Warden Boss 有攻击预警、瞄准/环形弹幕、狂暴二阶段和胜利结算。所有影响结果的规则都在 Rust 的固定 60Hz 模拟中执行。

## 操作

| 按键 | 功能 |
| --- | --- |
| `A` / `D` 或左右方向键 | 移动 |
| `Space` | 跳跃（短按小跳，长按高跳） |
| `J` / `K` | 射击 |
| `W` / 上方向键 | 向上瞄准 |
| `S` / 下方向键 | 蹲下 |
| `Esc` / `P` | 暂停 / 继续 |
| `R` | 重开任务 |
| `Ctrl+S` | 编辑器保存 |
| `Ctrl+Z` / `Ctrl+Shift+Z` | 撤销 / 重做 |

## 启动

要求：Rust stable、`wasm32-unknown-unknown` target、`wasm-bindgen-cli 0.2.130`、Node.js 20+。

```powershell
git clone https://github.com/louis-VI/micro-ue.git
cd micro-ue
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm --prefix web install
.\scripts\build.ps1
cargo run -p micro-ue-server
```

打开 <http://127.0.0.1:3000>。健康检查为 <http://127.0.0.1:3000/health>。

开发模式可另跑 `npm --prefix web run dev`，但 ZIP 导出依赖生产构建清单，请使用上述 Axum 生产服务验收导出。

## 静态部署

编辑器点击“导出”得到 `steel-breakout.zip`。解压后必须通过 HTTP 访问，不能直接使用 `file://`（浏览器会阻止 WASM 和 ES Module）。例如：

```powershell
python -m http.server 8080 --directory .\steel-breakout
```

打开 `http://127.0.0.1:8080`。根目录的 `index.html` 与 `player.html` 都是独立游戏入口。

## 验证

```powershell
.\scripts\verify.ps1
```

也可分步执行：

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p micro-ue-wasm --release --target wasm32-unknown-unknown
npm --prefix web test
npm --prefix web run build
npm --prefix web run test:e2e
```

端到端测试会生成：

- `web/artifacts/editor.png`：编辑器实机截图。
- `web/artifacts/gameplay.png`：实际 WASM 游戏截图。
- `web/artifacts/steel-breakout.zip`：本次构建导出的完整游戏。
- `web/artifacts/exported-game.png`：ZIP 经独立 Python 静态服务启动的截图。

Rust 集成测试还包含一个只发送输入、不修改坐标/生命值的机器人，会经过检查点、打出 Boss 二阶段并最终获胜。

## 结构

```text
crates/engine  确定性场景、物理、战斗、AI、Boss 与游戏规则
crates/wasm    wasm-bindgen JSON 适配器
server         Axum 静态服务和 /health
web/src/game   Canvas 渲染、固定步长运行、输入、程序化声音
web/src/editor 编辑命令、持久化、导入和 ZIP 导出
web/e2e        Chromium 端到端验收
```

## 当前边界

这是一个可扩展的 2D 微型引擎，不是完整 Unreal 复刻。目前目标是桌面键鼠和 Canvas 2D；尚未提供 3D、多人网络、蓝图可视化脚本、移动端触控或资源市场。关卡编辑器修改地形和 Actor，敌人属性与武器数值仍由 Rust 规则定义。


## 开源许可

项目代码、原创 Logo 与程序化游戏素材均以 [MIT License](LICENSE) 发布，可以自由使用、修改和再分发。矢量品牌资源位于 `docs/assets/`，支持 GitHub 明暗主题。
