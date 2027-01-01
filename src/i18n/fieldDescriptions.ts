// 配置项中英文注释说明
export interface FieldDescription {
  zh: string
  en: string
}

export interface ConfigFieldDescriptions {
  settings: { [key: string]: FieldDescription }
  configuration: { [key: string]: FieldDescription }
  event: { [key: string]: FieldDescription }
  eventRules: { [key: string]: FieldDescription }
  assistRules: { [key: string]: FieldDescription }
  entryList: { [key: string]: FieldDescription }
  bop: { [key: string]: FieldDescription }
}

export const fieldDescriptions: ConfigFieldDescriptions = {
  settings: {
    serverName: {
      zh: '在服务器列表中显示的名称',
      en: 'Name shown in the server list'
    },
    adminPassword: {
      zh: '用于管理服务器，留空则不设置',
      en: 'Leave blank to disable admin access'
    },
    password: {
      zh: '留空时，车手无需密码即可加入',
      en: 'Leave blank to join without a password'
    },
    spectatorPassword: {
      zh: '仅供观赛，不能参加比赛',
      en: 'For spectators who want to watch only'
    },
    centralEntryListPath: {
      zh: '中央参赛名单文件路径，用于多服务器共享同一参赛名单',
      en: 'Central entry list file path for sharing entry list across multiple servers'
    },
    carGroup: {
      zh: '允许参赛的车辆类别',
      en: 'Eligible car classes'
    },
    trackMedalsRequirement: {
      zh: '加入服务器所需的最低赛道奖牌数',
      en: 'Minimum track medals needed to join'
    },
    safetyRatingRequirement: {
      zh: '填 0–99 设置最低分，-1 表示不限',
      en: 'Minimum score (0–99), or -1 for no limit'
    },
    racecraftRatingRequirement: {
      zh: '填 0–99 设置最低分，-1 表示不限',
      en: 'Minimum score (0–99), or -1 for no limit'
    },
    maxCarSlots: {
      zh: '赛道最大车位取自手册的 Private server slots 列。',
      en: 'Track capacity follows the Private server slots column in the handbook.'
    },
    isRaceLocked: {
      zh: '开启后，正赛开始时停止接受新车手。',
      en: 'Prevents new drivers from joining during the race.'
    },
    isLockedPrepPhase: {
      zh: '准备阶段选项，当前服务器手册未说明具体行为。',
      en: 'Preparation option. Its behavior is undocumented in this handbook.'
    },
    shortFormationLap: {
      zh: '长编队圈仅限私服。',
      en: 'Long formation laps require a private server.'
    },
    dumpLeaderboards: {
      zh: '每节结束时将成绩写入 results 文件夹。',
      en: 'Saves standings to the results folder after each session.'
    },
    dumpEntryList: {
      zh: '排位结束时保存名单及默认发车位。',
      en: 'Saves entries and grid positions after qualifying.'
    },
    randomizeTrackWhenEmpty: {
      zh: '最后一名车手离开后换赛道并重置到 FP1。',
      en: 'Changes track and resets to FP1 when the last driver leaves.'
    },
    allowAutoDQ: {
      zh: '关闭后改罚 30 秒停走，管理员有 3 圈时间处理。',
      en: 'When off, a 30-second stop-and-go gives admins three laps to review.'
    },
    ignorePrematureDisconnects: {
      zh: '建议开启。关闭后可能断开约 5 秒无响应的连接。',
      en: 'Recommended. Turning this off can disconnect clients after five seconds of inactivity.'
    },
    formationLapType: {
      zh: '0 传统限速，1 自由编队（仅私服），3 标准位置引导',
      en: '0 legacy limiter, 1 free (private only), 3 position guidance'
    },
    configVersion: {
      zh: '配置文件版本号，用于兼容性检查',
      en: 'Configuration file version number for compatibility checking'
    }
  },
  configuration: {
    udpPort: {
      zh: 'UDP 端口，用于实时遥测数据传输',
      en: 'UDP port for real-time telemetry data transmission'
    },
    tcpPort: {
      zh: 'ACC 客户端连接端口',
      en: 'ACC client connection port'
    },
    maxConnections: {
      zh: '最大并发连接数',
      en: 'Maximum concurrent connections'
    },
    lanDiscovery: {
      zh: '启用局域网发现，0=禁用，1=启用',
      en: 'Enable LAN discovery, 0=disabled, 1=enabled'
    },
    registerToLobby: {
      zh: '注册到服务器大厅，0=禁用，1=启用',
      en: 'Register to server lobby, 0=disabled, 1=enabled'
    },
    configVersion: {
      zh: '配置文件版本号',
      en: 'Configuration file version number'
    }
  },
  event: {
    ambientTemp: {
      zh: '环境温度（摄氏度）',
      en: 'Ambient temperature in Celsius'
    },
    cloudLevel: {
      zh: '云层覆盖度（0-1）',
      en: 'Cloud coverage level (0-1)'
    },
    rain: {
      zh: '降雨强度（0-1）',
      en: 'Rain intensity (0-1)'
    },
    track: {
      zh: '比赛赛道名称',
      en: 'Race track name'
    },
    weatherRandomness: {
      zh: '0 静态，1–4 常规动态，5–7 剧烈变化',
      en: '0 static, 1–4 dynamic, 5–7 dramatic changes'
    },
    simracerWeatherConditions: {
      zh: '限制极端降雨和赛道湿度（实验性）',
      en: 'Limit extreme rain and track wetness (experimental)'
    },
    preRaceWaitingTimeSeconds: {
      zh: '赛前等待时间（秒）',
      en: 'Pre-race waiting time in seconds'
    },
    sessionOverTimeSeconds: {
      zh: '每节结束后的延长时间（秒）',
      en: 'Session overtime (s)'
    },
    postQualySeconds: {
      zh: '排位赛后等待时间（秒）',
      en: 'Post-qualification waiting time in seconds'
    },
    postRaceSeconds: {
      zh: '比赛后等待时间（秒）',
      en: 'Post-race waiting time in seconds'
    },
    isFixedConditionQualification: {
      zh: '排位赛固定天气条件',
      en: 'Fixed weather conditions for qualification'
    },
    configVersion: {
      zh: '配置文件版本号',
      en: 'Configuration file version number'
    }
  },
  eventRules: {
    qualifyStandingType: {
      zh: '排位赛站位类型，1=最快圈速，2=平均圈速（实验性）',
      en: 'Qualification standing type, 1=fastest lap, 2=average lap (experimental)'
    },
    pitWindowLengthSec: {
      zh: '进站窗口长度（秒），-1=无限制',
      en: 'Pit window length in seconds, -1=unlimited'
    },
    driverStintTimeSec: {
      zh: '车手单次驾驶时间上限（秒）',
      en: 'Maximum driver stint time in seconds'
    },
    mandatoryPitstopCount: {
      zh: '强制进站次数',
      en: 'Mandatory pit stop count'
    },
    maxTotalDrivingTime: {
      zh: '单名车手总驾驶上限（秒）',
      en: 'Total driving limit per driver (s)'
    },
    maxDriversCount: {
      zh: '单车最多车手数量',
      en: 'Maximum number of drivers per car'
    },
    tyreSetCount: {
      zh: '可用轮胎套数',
      en: 'Number of available tire sets'
    },
    isRefuellingAllowedInRace: {
      zh: '允许比赛中加油',
      en: 'Allow refueling during race'
    },
    isRefuellingTimeFixed: {
      zh: '固定加油时间',
      en: 'Fixed refueling time'
    },
    isMandatoryPitstopRefuellingRequired: {
      zh: '强制进站时必须加油',
      en: 'Refueling required during mandatory pit stop'
    },
    isMandatoryPitstopTyreChangeRequired: {
      zh: '强制进站时必须换胎',
      en: 'Tire change required during mandatory pit stop'
    },
    isMandatoryPitstopSwapDriverRequired: {
      zh: '强制进站时必须换车手',
      en: 'Driver swap required during mandatory pit stop'
    }
  },
  assistRules: {
    disableIdealLine: {
      zh: '禁用理想路线辅助，0=启用，1=禁用',
      en: 'Disable ideal line assist, 0=enabled, 1=disabled'
    },
    disableAutosteer: {
      zh: '禁用自动转向辅助',
      en: 'Disable auto-steer assist'
    },
    stabilityControlLevelMax: {
      zh: '最大稳定控制级别（0-100）',
      en: 'Maximum stability control level (0-100)'
    },
    disableAutoPitLimiter: {
      zh: '禁用自动限速器',
      en: 'Disable automatic pit limiter'
    },
    disableAutoGear: {
      zh: '禁用自动换挡',
      en: 'Disable automatic gear shifting'
    },
    disableAutoClutch: {
      zh: '禁用自动离合',
      en: 'Disable automatic clutch'
    },
    disableAutoEngineStart: {
      zh: '禁用自动启动引擎',
      en: 'Disable automatic engine start'
    },
    disableAutoWiper: {
      zh: '禁用自动雨刷',
      en: 'Disable automatic wipers'
    },
    disableAutoLights: {
      zh: '禁用自动车灯',
      en: 'Disable automatic lights'
    }
  },
  entryList: {
    teamName: {
      zh: '车队名称',
      en: 'Team name'
    },
    raceNumber: {
      zh: '车号为 1–998，-1 由车手选择',
      en: 'Race number 1–998 or -1 for driver choice'
    },
    defaultGridPosition: {
      zh: '默认发车位置',
      en: 'Default grid position'
    },
    ballastKg: {
      zh: '配重（千克）',
      en: 'Ballast in kg'
    },
    restrictor: {
      zh: '进气限制器（%）',
      en: 'Air restrictor percentage'
    },
    isServerAdmin: {
      zh: '设置为服务器管理员，0=否，1=是',
      en: 'Set as server administrator, 0=no, 1=yes'
    },
    forcedCarModel: {
      zh: '强制车辆型号，-1=自由选择',
      en: 'Forced car model, -1=free selection'
    },
    overrideCarModelForCustomCar: {
      zh: '覆盖自定义车的车辆型号',
      en: 'Override car model for custom car'
    },
    overrideDriverInfo: {
      zh: '覆盖车手信息',
      en: 'Override driver information'
    },
    customCar: {
      zh: '自定义车辆文件路径',
      en: 'Custom car file path'
    },
    driverCategory: {
      zh: '0 青铜、1 白银、2 黄金、3 白金',
      en: '0 Bronze, 1 Silver, 2 Gold, 3 Platinum'
    },
    firstName: {
      zh: '车手名字',
      en: 'Driver first name'
    },
    lastName: {
      zh: '车手姓氏',
      en: 'Driver last name'
    },
    playerID: {
      zh: 'SteamID（entrylist 中为 S + 17 位数字，如 S76561198360984000）',
      en: 'SteamID (in entrylist: capital S + 17 digits, e.g. S76561198360984000)',
    },
    shortName: {
      zh: '车手简写名称',
      en: 'Driver short name'
    },
    nationality: {
      zh: '国籍代码',
      en: 'Nationality code'
    },
    forceEntryList: {
      zh: '强制使用参赛名单，0=否，1=是',
      en: 'Force entry list, 0=no, 1=yes'
    }
  },
  bop: {
    track: {
      zh: '赛道名称',
      en: 'Track name'
    },
    carModel: {
      zh: '车辆型号 ID',
      en: 'Car model ID'
    },
    ballastKg: {
      zh: '配重调整（千克）',
      en: 'Ballast adjustment in kg'
    },
    restrictor: {
      zh: '进气限制器调整（%）',
      en: 'Air restrictor adjustment percentage'
    }
  }
}
