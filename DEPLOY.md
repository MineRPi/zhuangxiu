# 部署指南 — 装修进度管家

> 适合小范围使用（几个到几十个用户），单机部署方案。
> 服务器推荐：腾讯云轻量应用服务器 / 阿里云ECS（2核2GB，约 50元/月）

---

## 一、整体架构

```
用户 → 微信小程序 → HTTPS → Nginx (443) → Rust 后端 (:3000) → SQLite
                                ↓
                         Let's Encrypt SSL
```

## 二、服务器准备

### 2.1 选购服务器

推荐配置：

| 配置 | 说明 |
|------|------|
| 系统 | Ubuntu 22.04 LTS / Debian 12 |
| CPU | 2 核 |
| 内存 | 2 GB |
| 硬盘 | 40 GB (SSD) |
| 带宽 | 2 Mbps 起 |

**入门选择：** 腾讯云轻量应用服务器 2核2GB（约 50元/月）

### 2.2 初始设置

```bash
# 更新系统
sudo apt update && sudo apt upgrade -y

# 安装必要工具
sudo apt install -y git curl nginx certbot python3-certbot-nginx

# 安装 Rust（如果要在服务器上编译）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

---

## 三、部署后端

### 方案 A：在服务器上编译（推荐，兼容性最好）

```bash
# 1. 克隆代码
git clone <your-repo-url> /opt/zhuangxiu
cd /opt/zhuangxiu

# 2. 配置环境变量
cp backend/.env.example /opt/zhuangxiu/.env
vim /opt/zhuangxiu/.env   # 修改配置（见下方说明）

# 3. 编译
cd backend
cargo build --release
cp target/release/zhuangxiu-backend /opt/zhuangxiu/zhuangxiu-server

# 4. 创建数据库目录
mkdir -p /opt/zhuangxiu/data
```

### 方案 B：本地编译后上传

```bash
# 本地编译
cd backend
cargo build --release

# 上传到服务器
scp target/release/zhuangxiu-backend user@your-server:/opt/zhuangxiu/zhuangxiu-server
scp -r backend/data user@your-server:/opt/zhuangxiu/
```

### 3.1 配置 systemd 服务

```bash
# 复制服务文件
sudo cp deploy/zhuangxiu.service /etc/systemd/system/

# 创建运行用户
sudo useradd -r -s /bin/false www-data  # 通常已存在

# 设置权限
sudo chown -R www-data:www-data /opt/zhuangxiu
sudo chmod 755 /opt/zhuangxiu/zhuangxiu-server

# 启动服务
sudo systemctl daemon-reload
sudo systemctl enable zhuangxiu
sudo systemctl start zhuangxiu

# 检查状态
sudo systemctl status zhuangxiu
```

---

## 四、配置 Nginx 反向代理 + SSL

### 4.1 Nginx 配置

```bash
# 假设你有域名并已解析到服务器 IP
# 假设域名为: zhuangxiu.example.com

# 修改 nginx.conf 中的域名
sudo cp deploy/nginx.conf /etc/nginx/sites-available/zhuangxiu
sudo vim /etc/nginx/sites-available/zhuangxiu  # 替换 your-domain.com

# 启用站点
sudo ln -s /etc/nginx/sites-available/zhuangxiu /etc/nginx/sites-enabled/
sudo nginx -t  # 测试配置
sudo systemctl reload nginx
```

### 4.2 申请 SSL 证书

```bash
# 先确保域名已解析到服务器，且 Nginx 配置正确
sudo certbot --nginx -d zhuangxiu.example.com

# 自动续期测试
sudo certbot renew --dry-run
```

### 4.3 验证

```bash
# 测试 API
curl https://zhuangxiu.example.com/health
# 预期: {"status":"ok"}
```

---

## 五、环境变量配置

```bash
# 编辑 /opt/zhuangxiu/.env

HOST=0.0.0.0                       # 监听所有网卡（Nginx 反代需要）
PORT=3000                          # 后端端口
DATABASE_URL=data/zhuangxiu.db     # SQLite 文件路径

JWT_SECRET=<随机字符串>             # openssl rand -hex 32
WECHAT_APP_ID=wx000000000000000    # 小程序 AppID
WECHAT_APP_SECRET=<你的 AppSecret> # 小程序 AppSecret
ENCRYPT_KEY=<16位十六进制>          # openssl rand -hex 16
```

> ⚠️ **JWT_SECRET** 和 **ENCRYPT_KEY** 生产环境必须改为随机字符串！
> ```bash
> # 生成随机密钥
> openssl rand -hex 32  # 用于 JWT_SECRET
> openssl rand -hex 16  # 用于 ENCRYPT_KEY
> ```

---

## 六、微信小程序配置

### 6.1 注册小程序

1. 打开 [微信公众平台](https://mp.weixin.qq.com/)
2. 注册小程序账号（需个人或企业身份）
3. 获取 AppID 和 AppSecret

### 6.2 配置合法域名

在小程序后台 → 开发管理 → 开发设置：

| 配置项 | 值 |
|--------|-----|
| `request 合法域名` | `https://zhuangxiu.example.com` |
| `socket 合法域名` | (不需要) |
| `uploadFile 合法域名` | (不需要) |

### 6.3 修改前端 API 地址

编辑 `miniprogram/utils/api.js` 中的 `BASE_URL`：

```javascript
// 开发环境
const BASE_URL = 'http://localhost:3000';

// 生产环境
const BASE_URL = 'https://zhuangxiu.example.com';
```

### 6.4 上传小程序

```bash
# 使用微信开发者工具
# 1. 打开 miniprogram/ 目录
# 2. 填入 AppID
# 3. 点击「上传」
# 4. 在小程序后台提交审核
```

---

## 七、运维命令

```bash
# 查看服务状态
sudo systemctl status zhuangxiu

# 查看实时日志
sudo journalctl -u zhuangxiu -f

# 重启服务（更新二进制后）
sudo systemctl restart zhuangxiu

# 备份数据库
cp /opt/zhuangxiu/data/zhuangxiu.db /opt/zhuangxiu/data/zhuangxiu.db.$(date +%Y%m%d)

# 定时备份（crontab -e 添加）
# 0 3 * * * cp /opt/zhuangxiu/data/zhuangxiu.db /opt/zhuangxiu/backup/zhuangxiu.db.$(date +\%Y\%m\%d)
```

---

## 八、更新流程

```bash
# 1. 拉取最新代码
cd /opt/zhuangxiu
git pull

# 2. 编译
cd backend
cargo build --release

# 3. 停止服务 → 替换 → 启动
sudo systemctl stop zhuangxiu
cp target/release/zhuangxiu-backend /opt/zhuangxiu/zhuangxiu-server
sudo systemctl start zhuangxiu

# 4. 验证
curl https://zhuangxiu.example.com/health
```

---

## 九、成本估算

| 项目 | 月费 |
|------|------|
| 云服务器（2核2GB） | ~50元 |
| 域名（.com/.cn） | ~5元/月（年付） |
| SSL 证书 | 免费（Let's Encrypt） |
| 合计 | **~55元/月** |

---

## 十、常见问题

**Q: 为什么不用 MySQL/PostgreSQL？**
A: SQLite 对小规模用户完全够用，零运维成本。几十个用户、几十 MB 数据量 SQLite 轻松应对。如果未来用户量增长到几百以上，可以迁移到 PostgreSQL。

**Q: AI 功能需要额外费用吗？**
A: AI 功能使用你自己的 API Key（如 DeepSeek、OpenAI）。DeepSeek 的 API 非常便宜，日常使用几块钱一个月就够了。

**Q: 微信订阅消息提醒能直接工作吗？**
A: 需要先在微信公众平台申请订阅消息模板审核通过。未通过前，提醒功能会在后台记录日志但不实际推送。
