# qsolog SQLite Schema

数据库文件：`~/.config/bczhc/qsolog/log.db`（SQLite 3，由 rusqlite `bundled` 打开）。

## 表结构

只有一张表 `general`（单一类型，不再区分 General / Satellite）。首次访问时懒建表（`CREATE TABLE IF NOT EXISTS`）。

| 列名 | 类型 | 说明 | ADIF 导出字段 |
|---|---|---|---|
| `id` | INTEGER PRIMARY KEY AUTOINCREMENT | 主键 | — |
| `call` | TEXT NOT NULL | 呼号 | `CALL` |
| `date` | TEXT NOT NULL | UTC 日期 `yyyyMMdd` | `QSO_DATE` |
| `time` | TEXT NOT NULL | UTC 时间 `HHMM` | `TIME_ON` |
| `rst_sent` | TEXT NOT NULL DEFAULT '' | 发出信号报告 | `RST_SENT` |
| `rst_rcvd` | TEXT NOT NULL DEFAULT '' | 收到信号报告 | `RST_RCVD` |
| `mode` | TEXT NOT NULL DEFAULT '' | 模式（可为 submode，导出拆 `MODE`+`SUBMODE`） | `MODE`/`SUBMODE` |
| `freq` | TEXT NOT NULL DEFAULT '' | 发射频率 MHz | `FREQ` |
| `freq_rx` | TEXT NOT NULL DEFAULT '' | 接收频率 MHz | `FREQ_RX` |
| `grid` | TEXT NOT NULL DEFAULT '' | 对方网格 | `GRIDSQUARE` |
| `comment` | TEXT NOT NULL DEFAULT '' | 备注（单行） | `COMMENT` |
| `note` | TEXT NOT NULL DEFAULT '' | 备注（多行） | `NOTES` |
| `qth` | TEXT NOT NULL DEFAULT '' | 对方位置 | `QTH` |
| `rig` | TEXT NOT NULL DEFAULT '' | 对方设备 | `RIG` |
| `ant` | TEXT NOT NULL DEFAULT '' | 对方天线 | `APP_QSOLOG_ANT` |
| `pwr` | TEXT NOT NULL DEFAULT '' | 对方功率 | `RX_PWR` |
| `my_qth` | TEXT NOT NULL DEFAULT '' | 本站位置 | `APP_QSOLOG_MY_QTH` |
| `my_rig` | TEXT NOT NULL DEFAULT '' | 本站设备 | `MY_RIG` |
| `my_ant` | TEXT NOT NULL DEFAULT '' | 本站天线 | `MY_ANTENNA` |
| `my_pwr` | TEXT NOT NULL DEFAULT '' | 本站功率 | `TX_PWR` |
| `my_grid` | TEXT NOT NULL DEFAULT '' | 本站网格 | `MY_GRIDSQUARE` |
| `band` | TEXT NOT NULL DEFAULT '' | 发射波段 | `BAND` |
| `band_rx` | TEXT NOT NULL DEFAULT '' | 接收波段 | `BAND_RX` |
| `op` | TEXT NOT NULL DEFAULT '' | 对方操作员姓名 | `NAME` |
| `my_op` | TEXT NOT NULL DEFAULT '' | 本站操作员姓名 | `MY_NAME` |
| `prop_mode` | TEXT NOT NULL DEFAULT '' | 传播模式（enum） | `PROP_MODE` |
| `sat_name` | TEXT NOT NULL DEFAULT '' | 卫星名 | `SAT_NAME` |

## 配置文件

`~/.config/bczhc/qsolog/config.json`，JSON 格式，跨会话保留：

- 本站信息（retain）：`myOp` / `myQth` / `myRig` / `myAnt` / `myPwr` / `myGrid`
- 卫星 Quick Log 默认值：`satName` / `uplinkBand` / `downlinkBand`

## 去重逻辑

插入前先按 `call`（大小写不敏感）与 `date` 过滤，再在内存中比较：`call` 相同、`date` 相同、`time` 相差 ≤15 分钟、`freq` 数值相等（空=空）、`mode` 相同（大小写不敏感）。

## enum 校验

提交时对 `mode`、`band`、`band_rx`、`prop_mode` 做严格校验，非法则拦截提交。
