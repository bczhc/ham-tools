# BD4WMQ 电台软硬件工作流手册

记录当前以 **Yaesu FT-710** 为核心的个人业余无线电软硬件整套架构、硬件联动原理和日常操作流，方便随时回查。

---

## 一、整套系统全景

```text
                           ┌────────────────────────────┐
                           │       Yaesu FT-710         │
                           │  CP2105 双串口 + 音频口     │
                           └───┬──────────┬─────────┬───┘
                  CAT (if00)   │   Keyer  │  RX音频  │
                  FA;/MD0;     │  DTR+RTS │ PipeWire│
                               ▼          ▼         ▼
                     ┌────────────────────────┐   ┌───────────────────────────────┐
                     │     ft710-server       │   │            cw-tui             │
                     │  (TCP 127.0.0.1:6789)  │◀─▶│  - 700Hz AGC不变 CW静噪       │
                     └───────────┬────────────┘   │  - Wayland 顶角红点悬浮窗      │
                                 │ TCP            │  - 14种合成侧音 / 键盘发报     │
                        ┌────────┘                │  - 采样级 RX .jsonl 事件日志   │
                        ▼                         └───────────────┬───────────────┘
                ┌──────────────┐                                  │ USB CDC (c0de:cafe)
                │    not1mm    │                                  │ 单字节超低延迟协议
                │ (比赛日志软件)│                                  ▼
                └──────────────┘                 ┌────────────────────────────────┐
                                                 │     板1: pico-interface        │
                                                 │  GP2/GP3 ◀── 双桨电键 (Dit/Dah) │
                                                 │  GP14    ──▶ 实体 CW 信号余辉灯  │
                                                 │  GP4     ──▶ TX/充电控制线      │
                                                 └────────────────┬───────────────┘
                                                                  │ Active-LOW 单线
                                                                  ▼
                                                 ┌────────────────────────────────┐
                                                 │  板2: pico-xt60-controller     │
                                                 │  GP20 (上拉输入)                │
                                                 │  GP1 = !GP20 ──▶ XT60 充电门控  │
                                                 └────────────────────────────────┘
```

---

## 二、核心“神操作”拆解

### 1. 静音电池收信 + 发射瞬间自动接通充电器（双 RP2040 串级门控）

为了在接收时彻底摆脱开关电源/充电器带来的 HF QRM 底噪，同时又不想纯靠电池打着打着没电，用了**两块 Raspberry Pi Pico (RP2040)** 串级联动：

1. **平时接收（RX）/ 空闲 / 掉线（Fail-Safe）**：
   - `pico-interface` 的 `GP4` 保持内部上拉 `HIGH`；
   - `pico-xt60-controller` 读到 `GP20 = HIGH` → 输出 `GP1 = LOW`；
   - **XT60 充电器断开**，电台纯吃电池，接收底噪干干净净。
2. **发射瞬间（TX）**：
   - `ft710-server` 在打开 PTT 时以亚毫秒延迟通过 TCP 推送 `!tx 1`；
   - `cw-tui` 的 TCP 读取线程立刻向 `pico-interface` 发送单字节 `0x21`；
   - `pico-interface` 把 `GP4` 拉低（Active-LOW）→ `pico-xt60-controller` 检测到 `GP20 = LOW` → 输出 `GP1 = HIGH`；
   - **XT60 充电器/外电门控接通**（发射瞬间不怕底噪，顺便补电或提供发射供电）；发射结束 `!tx 0` → `0x20` → 立刻切回安静电池接收。
3. **手动强制充电模式**：
   - 在 `cw-tui` 里按 **`c`**（或鼠标点 `CHG`）可在 `AUTO`（跟随 TX）与 `ON`（强制持续充电，不受 TX/RX 或服务断开影响）之间切换。
4. **安全兜底**：
   - 上电、复位、USB 断开、TCP 断开或退出 `cw-tui` 时，`GP4` 与 `GP14` 均自动回到安全非激活态 `HIGH` → `GP1 = LOW`。

> 详细引脚与单字节协议见 [pico-interface/PROTOCOL.md](./pico-interface/PROTOCOL.md)。

---

### 2. 超低延迟 700 Hz CW 静噪 + 双重视觉守听

在 `cw-tui` 中直接从 PipeWire/PulseAudio 采集电台 RX 音频，实现：

- **AGC 不变 5-bin 频谱纯度检测**（`Purity ±60Hz` / `Narrow 1-bin` / `Level dBFS`）：电台 AGC 起控或底噪起伏时依然能稳定识别 CW 单音信号。
- **12.7 ms 群延迟 Lookahead**：提前开门，不吞掉来报的第一个点（dit）。
- **无挂起（no-hang）双重视觉提示**（即使按 `m` 把电脑音频完全静音，依然有效）：
  - **屏幕端**：Wayland `zwlr_layer_shell_v1` 顶角红点悬浮提示（鼠标穿透，`o` 键开关）；
  - **桌面实体灯**：驱动 `pico-interface` `GP14`（30.5 kHz 12-bit PWM，~10 ms 快启 + ~180 ms 伽马校正指数余辉），桌面一眼就能看到频点上有没有人在呼叫。
- **采样级 RX 事件日志**：所有无挂起阈值通断自动按采样时钟精度记录到 `~/.local/share/ft710-ctl/logs/rx-YYYY-MM-DD.jsonl`，附带纯度/频偏/电台频率/本机 TX 区间，供事后离线 CW 解码分析（规范见 [ft710-ctl/RX_LOG_FORMAT.md](./ft710-ctl/RX_LOG_FORMAT.md)）。

---

### 3. 替代 `flrig`/`rigctld` 的纯 Rust 手动 CW 键控与 CAT 服务

- **`ft710-server`** 直接接管 FT-710 的 CP2105 双串口（`if00` CAT + `if01` 键控），支持 USB 拔插后自动检测与无感重连。
- **手动 CW 模式（RTS = PTT 保持，DTR = 载波键控）**：发宏发报没有 break-in 尾音拖曳，也不会每个字符咔哒咔哒响继电器；手键模式下支持实时调整 `BK-DELAY`（`Shift+↑/↓`）。
- **一机多端共享**：`not1mm`（F 键比赛宏 + 读频/模式）与 `cw-tui`（双桨手键 `keyer-lib` 消抖 + Ultimatic + `Ctrl+K` 键盘流式发报 + `Tab` 切换 14 种侧音 + `Ctrl+B` 本地静音练习）同时复用同一个 `127.0.0.1:6789` 服务。

---

### 4. FT8 全键盘流工作台

- 自定义 Fork 的 WSJT-X（`/mnt/nvme/open-source/wsjtx`）内置本地 Unix socket NDJSON 服务（`ControlServer`）和可选的 `--tx-serial` 外部串口 T/R 开关（`1\n -> ACK 1` / `0\n -> ACK 0`）。
- 配套纯 Rust 客户端 `ft8-tui`：GridTracker 风格 Call Roster、全局过滤、内联编辑 LogQSO、以及完整 ADIF 日志浏览器。

---

### 5. 全模式日志闭环（`qsolog` + `not1mm` + `wsjtx` → `hamlog`）

所有路径集中在单一配置文件 `~/.config/hamlog.toml`（零隐藏硬编码），总日志仓库 `~/Documents/业余无线电/日志` 同步至私有 GitHub 仓库 `bczhc/ham-logs`：

```text
qsolog (SQLite: ~/.config/bczhc/qsolog/log.db) ──临时导出──┐
wsjtx  (live:   ~/.local/share/WSJT-X/wsjtx_log.adi)       │
        └─▶ 无损同步 current.adi (清空时自动捞旧记录进 archive.adi)
not1mm (比赛导出 .adi, 已内置自动输出 MY_GRIDSQUARE) ───────┤──▶ hamlog sync
pota   (户外活动 .adi) ────────────────────────────────────┘         │
                                                                     ▼
                                                          merged_all.adi (全量总表)
                                                           ├─▶ hamlog adimark (纸质 QSL 管理)
                                                           ├─▶ hamlog lotw    (按网格分台上传 LoTW)
                                                           └─▶ hamlog grids / status
```

---

## 三、日常命令速查

```bash
# 1. CW 日常通联 / 守听
ft710-server --wpm 21 &
cw-tui -t 70 --hang 1000 --dot-size 64 --tone 700

# 2. CW / SSB 比赛（先开 ft710-server）
not1mm

# 3. FT8 通联（先开 wsjtx）
ft8-tui                                           # 或加 -e ~/Documents/业余无线电/日志/wsjtx/archive.adi 判 B4

# 4. 日常记录 & 纸质 QSL
qsolog                                            # 日常 QSO 日志 GUI
hamlog adimark                                    # 用总表打开纸质 QSL 标注 GUI

# 5. 日志汇总、查看、上传、上云备份
hamlog sync -c                                    # 一键导出 + 备DB + 无损同步WSJT-X + 合并 + git commit
git -C ~/Documents/业余无线电/日志 push            # 推送到私有仓库 bczhc/ham-logs
hamlog status                                     # 总览统计与最近 5 条 QSO
hamlog grids                                      # 检查 MY_GRIDSQUARE 分布与缺失
hamlog lotw -a compliant                          # 按网格拆分调用 tqsl 上传 LoTW
hamlog config                                     # 查看 ~/.config/hamlog.toml 解析后的全部路径

# 6. 刷写两块 RP2040 固件
cd ~/code/ham-tools/pico-interface && ./flash-pico
cd ~/code/ham-tools/pico-xt60-controller && ./flash-pico
```
