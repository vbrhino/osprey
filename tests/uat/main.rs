//! User-acceptance scenarios: the real app in a test window, driven by accessible labels on the
//! seeded demo data (`demo_shop` on SQL Server, `shop:*` on Redis), leaving a screenshot per step
//! under `target/uat/`.

mod es;
mod panels;
mod redis;
mod sql;
mod support;
