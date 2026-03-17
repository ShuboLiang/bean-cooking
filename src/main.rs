mod domain;
mod application;
mod infrastructure;

use infrastructure::config::{establish_connection, JwtConfig};
use infrastructure::http::routes::{create_routes, AppState};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化 tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    // 加载环境变量
    dotenv::dotenv().ok();

    // 加载 JWT 配置
    let jwt_config = JwtConfig::from_env()
        .map_err(|e| anyhow::anyhow!("JWT 配置加载失败: {}", e))?;
    tracing::info!("✅ JWT 配置加载成功");

    // 建立数据库连接
    let db = establish_connection().await?;
    tracing::info!("✅ 数据库连接成功");

    // 创建应用状态
    let state = AppState::new(db, jwt_config);

    // 创建路由
    let app = create_routes(state);

    // 绑定地址
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("🚀 服务器启动在 http://{}", addr);

    // 启动服务器
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
