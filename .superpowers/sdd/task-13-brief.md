# Task 13: 通知推送（定时提醒）

**Goal:** 实现定时检查装修进度，根据时间推进发送微信订阅消息提醒。

**Files:**
- Create: `backend/src/service/scheduler.rs` — 定时任务
- Create: `backend/src/api/notification.rs` — 订阅消息注册
- Modify: `backend/Cargo.toml` — 添加 `tokio-cron-scheduler`
- Modify: `backend/src/main.rs` — 启动调度器
- Modify: `backend/src/api/mod.rs` — 注册通知路由

**Cargo.toml 添加：**
```toml
tokio-cron-scheduler = "0.11"
```

**scheduler.rs 逻辑：**
```rust
use tokio_cron_scheduler::{Job, JobScheduler};

pub async fn start(pool: DbPool, config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let sched = JobScheduler::new().await?;

    // 每天 09:00 检查
    let job = Job::new_async("0 9 * * * *", move |_uuid, _lock| {
        Box::pin(async {
            tracing::info!("Running daily notification check");
            check_and_notify(&pool, &config).await;
        })
    })?;
    sched.add(job).await?;
    sched.start().await?;
    Ok(())
}

async fn check_and_notify(pool: &DbPool, config: &Config) {
    // 1. 查出所有 status='ongoing' 的项目
    // 2. 对每个项目，找到 status='in_progress' 的阶段
    // 3. 根据时间计算提醒类型：
    //    - actual_start 是今天 → "阶段开始" 提醒
    //    - 已用时超过 duration_max → "超时" 提醒
    //    - 已用时超过 duration_min * 0.7 → "过半" 进度提醒
    // 4. 查 notification_logs 去重，避免重复发送
    // 5. 调用微信 UniformMessage 接口发送订阅消息
    // 6. 记录到 notification_logs
}
```

**通知触发场景：**
1. **阶段开始** — 当前阶段 actual_start 是今天 → "您的项目进入「XX阶段」，预计 X-Y 天"
2. **阶段过半** — 已用时 ≥ duration_min × 0.7 → "XX阶段已过半，请关注进度"  
3. **阶段超时** — 已用时 > duration_max → "XX阶段已超过建议工期 X 天"

**微信订阅消息发送：**
```rust
// 通过微信 UniformMessage 接口发送
// POST https://api.weixin.qq.com/cgi-bin/message/subscribe/send?access_token=TOKEN
let body = json!({
    "touser": user.openid,
    "template_id": "...",
    "data": {
        "thing1": { "value": content },
        "time2": { "value": time },
    }
});
```

**notification.rs API 路由：**
```
POST /api/subscribe  — 用户订阅某阶段的提醒（存用户订阅关系）
GET  /api/notifications  — 查询通知历史
```

**main.rs 添加：**
```rust
#[tokio::main]
async fn main() {
    // ... existing code ...
    db::migrate::run(&pool).expect("...");
    
    // 启动定时调度器
    tokio::spawn(async move {
        service::scheduler::start(pool_clone, config_clone).await
            .expect("Scheduler failed");
    });
    
    let app = api::router(pool, config.clone());
    // ... server start ...
}
```

**温馨提示：** 订阅消息需要微信小程序模板消息审核通过，开发阶段可以先记录日志，实际推送后续开启。

Work from: `d:\Code\SelfCode\zhuangxiu`
