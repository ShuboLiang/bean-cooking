use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

/// 默认每页条数
const DEFAULT_PAGE_SIZE: u64 = 20;
/// 最大每页条数
const MAX_PAGE_SIZE: u64 = 100;

/// 分页请求参数
#[derive(Debug, Clone, Deserialize, ToSchema, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PaginationParams {
    /// 页码，从 1 开始，默认 1
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数，默认 20，最大 100
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

fn default_page() -> u64 {
    1
}

fn default_page_size() -> u64 {
    DEFAULT_PAGE_SIZE
}

impl PaginationParams {
    pub fn new(page: u64, page_size: u64) -> Self {
        Self { page, page_size }
    }

    /// 返回归一化后的分页参数，确保在合理范围内
    pub fn normalized(self) -> Self {
        Self {
            page: if self.page == 0 { 1 } else { self.page },
            page_size: self.page_size.clamp(1, MAX_PAGE_SIZE),
        }
    }

    /// 计算数据库查询的 offset
    pub fn offset(&self) -> u64 {
        (self.page - 1) * self.page_size
    }

    /// 获取 limit
    pub fn limit(&self) -> u64 {
        self.page_size
    }
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: default_page(),
            page_size: default_page_size(),
        }
    }
}

/// 分页响应
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PaginatedResponse<T: Serialize> {
    /// 数据列表
    pub data: Vec<T>,
    /// 总条数
    pub total: u64,
    /// 当前页码
    pub page: u64,
    /// 每页条数
    pub page_size: u64,
    /// 总页数
    pub total_pages: u64,
}

impl<T: Serialize> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, total: u64, params: &PaginationParams) -> Self {
        let total_pages = if total == 0 {
            0
        } else {
            (total + params.page_size - 1) / params.page_size
        };
        Self {
            data,
            total,
            page: params.page,
            page_size: params.page_size,
            total_pages,
        }
    }
}
