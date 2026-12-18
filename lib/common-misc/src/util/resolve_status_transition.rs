/// 解析状态转换，判断是否需要执行或撤销业务操作。
///
/// # 参数
/// - `old_status`：原状态，`None` 表示新增业务对象。
/// - `new_status`：新状态，`None` 表示删除业务对象。
/// - `inactive_statuses`：不触发业务操作的状态集合。
/// - `active_statuses`：触发业务操作的状态集合。
///
/// # 返回值
/// - `Some(true)`：新增生效对象，或从非生效状态进入生效状态，需要执行业务操作。
/// - `Some(false)`：删除生效对象，或从生效状态进入非生效状态，需要撤销业务操作。
/// - `None`：状态变化不影响业务操作，无需处理。
///
/// # 注意
/// - 两个状态集合应互斥，并覆盖所有合法状态。
/// - `old_status` 为 `None` 表示新增，不代表原状态未知。
/// - `new_status` 为 `None` 表示删除，不代表未修改状态。
pub fn resolve_transition<T: PartialEq>(
    old_status: &Option<T>,
    new_status: &Option<T>,
    inactive_statuses: &Vec<T>,
    active_statuses: &Vec<T>,
) -> Option<bool> {
    match (old_status, new_status) {
        // 新增
        (None, Some(new_status)) if active_statuses.contains(new_status) => Some(true),

        // 删除
        (Some(old_status), None) if active_statuses.contains(old_status) => Some(false),

        // 非生效 -> 生效
        (Some(old_status), Some(new_status))
            if inactive_statuses.contains(old_status) && active_statuses.contains(new_status) =>
        {
            Some(true)
        }

        // 生效 -> 非生效
        (Some(old_status), Some(new_status))
            if active_statuses.contains(old_status) && inactive_statuses.contains(new_status) =>
        {
            Some(false)
        }

        // 无需处理
        _ => None,
    }
}
