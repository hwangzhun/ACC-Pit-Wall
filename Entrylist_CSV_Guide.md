# CSV 导入格式详解 (Entrylist CSV Guide)

[中文版](#1-表头字段说明) | [English](#1-header-field-descriptions)

---

## 中文版 (Chinese)

导入 CSV 时，请确保包含以下表头，并严格遵守字段要求。

### 1. 表头字段说明

| 字段名 (Header) | 说明 | 必填 | 备注 / 取值示例 |
| :--- | :--- | :--- | :--- |
| **playerID** | 车手的 SteamID64 | 是 | 17 位数字，可带 S 前缀 |
| **teamName** | 队伍名称 | 否 | 按队名和车号共同分组 |
| **raceNumber** | 赛车编号 | 否 | 1–998，留空或 -1 由车手选择 |
| **defaultGridPosition** | 初始发车顺位 | 否 | 整数。若不填则按服务器默认规则 |
| **firstName** | 名字 (First Name) | 否 | 字符串 |
| **lastName** | 姓氏 (Last Name) | 否 | 字符串 |
| **shortName** | 简称 (3位) | 否 | 3 位大写字母 (如 `ZHA`) |
| **overrideDriverInfo** | 是否覆盖玩家信息 | 否 | `1`: 覆盖 (使用此处填写的姓名/国家); `0`: 不覆盖 |
| **isServerAdmin** | 是否设为管理员 | 否 | `1`: 是; `0`: 否 |
| **nationality** | 国家/地区 ID | 否 | 请参考 [id_reference.md](id_reference.md) |
| **driverCategory** | 车手等级 | 否 | `0`: Bronze, `1`: Silver, `2`: Gold, `3`: Platinum |
| **forcedCarModel** | 强制车辆 ID | 否 | 请参考 [id_reference.md](id_reference.md) |
| **ballastKg** | 额外配重 (kg) | 否 | 0-100 范围内的数值 |
| **restrictor** | 进气限制 (%) | 否 | 0-20 范围内的数值 |

### 2. 自动编队逻辑
相同车队名和车号的行会组成一辆车。不同车号会分车，车辆设置冲突时先修正再导入。队名和指定车号均缺省时，每行单独成车。人数请对照赛事规则。导入预览中可选择追加或替换，确认前不会改动现有名单。

### 3. CSV 文件要求
- **编码**：建议使用 **UTF-8** 编码，以防止中文姓名出现乱码。
- **分隔符**：支持英文逗号或制表符。

---

## English Version

Please ensure your CSV includes the following headers and adheres to the field requirements.

### 1. Header Field Descriptions

| Header | Description | Required | Notes / Examples |
| :--- | :--- | :--- | :--- |
| **playerID** | Driver's SteamID64 | Yes | 17 digits with an optional S prefix |
| **teamName** | Team Name | No | Grouped by team name and race number. |
| **raceNumber** | Race Number | No | 1–998. Leave blank or use -1 for driver choice. |
| **defaultGridPosition** | Initial Grid Position | No | Integer. Follows server defaults if empty. |
| **firstName** | First Name | No | String (can be empty) |
| **lastName** | Last Name | No | String |
| **shortName** | Short Name (3 chars) | No | 3 uppercase letters (e.g., `DOE`) |
| **overrideDriverInfo** | Override Info | No | `1`: Yes (use CSV info); `0`: No (use Steam profile) |
| **isServerAdmin** | Set as Admin | No | `1`: Yes; `0`: No |
| **nationality** | Nationality ID | No | Refer to [id_reference.md](id_reference.md) |
| **driverCategory** | Driver Category | No | `0`: Bronze, `1`: Silver, `2`: Gold, `3`: Platinum |
| **forcedCarModel** | Forced Car Model ID | No | Refer to [id_reference.md](id_reference.md) |
| **ballastKg** | Ballast (kg) | No | 0–100 kg. |
| **restrictor** | Restrictor (%) | No | 0–20%. |

### 2. Auto-Grouping Logic
Drivers with matching team names and race numbers share one car. Different numbers create separate entries. Rows with neither a team name nor an assigned number are kept separate. Resolve conflicting car settings and check crew sizes against event rules. Choose append or replace in the preview before confirming.

### 3. CSV Requirements
- **Encoding**: **UTF-8** is recommended to prevent character corruption.
- **Delimiter**: Use a comma or tab.

---

### 📋 示例数据 / Sample Data
```csv
playerID,teamName,raceNumber,defaultGridPosition,firstName,lastName,shortName,overrideDriverInfo,isServerAdmin,nationality,driverCategory,forcedCarModel,ballastKg,restrictor
76561199873811908,SpeedMaster,10,,San,Zhang,ZHA,1,0,35,0,30,0,0
76561199873811907,SpeedMaster,10,,Si,Li,LIS,1,0,35,0,30,0,0
76561199873811901,SoloRacer,22,,John,Doe,DOE,1,1,39,2,32,10,0
```

### 💡 小贴士 / Tips
- **Excel**: Edit in Excel and "Save As" `CSV (Comma delimited) (*.csv)`.
- **IDs**: Always use numeric IDs for `forcedCarModel` and `nationality`.
- **SteamID**: Use online lookup tools if you are unsure of a driver's SteamID64.
