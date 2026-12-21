use kilnonedre_common_type::{EntityStatus, GenerationStatus};

/// 解析状态转换，判断是否需要执行或撤销业务操作。
///
/// # 参数
/// - `old_status`：原实体状态与业务状态，`None` 表示原对象不存在。
/// - `new_status`：新实体状态与业务状态，`None` 表示新对象不存在。
/// - `inactive_statuses`：不触发业务操作的业务状态集合。
/// - `active_statuses`：触发业务操作的业务状态集合。
///
/// # 返回值
/// - `Some(true)`：从非生效状态进入生效状态，需要执行业务操作。
/// - `Some(false)`：从生效状态进入非生效状态，需要撤销业务操作。
/// - `None`：状态变化不影响业务操作，无需处理。
///
/// # 注意
/// - 两个业务状态集合应互斥，并覆盖所有合法业务状态。
/// - 状态为 `None` 时，视为非生效状态。
/// - 实体状态为 `Deleted` 时，无论业务状态如何，均视为非生效状态。
/// - 实体状态为 `Active` 且业务状态属于 `active_statuses` 时，视为生效状态。
pub fn resolve_transition<T: PartialEq>(
    old_status: &Option<(EntityStatus, T)>,
    new_status: &Option<(EntityStatus, T)>,
    inactive_statuses: &Vec<T>,
    active_statuses: &Vec<T>,
) -> Option<bool> {
    let is_active = |status: &Option<(EntityStatus, T)>| match status {
        Some((EntityStatus::Active, status)) => active_statuses.contains(status),
        _ => false,
    };

    let is_inactive = |status: &Option<(EntityStatus, T)>| match status {
        None | Some((EntityStatus::Deleted, _)) => true,
        Some((EntityStatus::Active, status)) => inactive_statuses.contains(status),
    };

    if is_inactive(old_status) && is_active(new_status) {
        Some(true)
    } else if is_active(old_status) && is_inactive(new_status) {
        Some(false)
    } else {
        None
    }
}

/// 结合生成状态解析状态转换，判断是否需要执行、重新执行或撤销业务操作。
///
/// # 参数
/// - `old_status`：原实体状态与业务状态，`None` 表示原对象不存在。
/// - `new_status`：新实体状态与业务状态，`None` 表示新对象不存在。
/// - `inactive_statuses`：不触发业务操作的业务状态集合。
/// - `active_statuses`：触发业务操作的业务状态集合。
/// - `generation_status`：当前资源生成状态。
///
/// # 返回值
/// - `Some(true)`：需要执行业务操作或重新执行业务操作。
/// - `Some(false)`：需要撤销业务操作。
/// - `None`：无需处理。
///
/// # 注意
/// - 保留原有状态转换逻辑，状态转换优先于生成状态。
/// - 当原状态与新状态均为生效状态时：
///   - `Pending`：需要执行业务操作。
///   - `Outdated`：需要重新执行业务操作。
///   - `Generated`：无需处理。
pub fn resolve_transition_with_generation_status<T: PartialEq>(
    old_status: &Option<(EntityStatus, T)>,
    new_status: &Option<(EntityStatus, T)>,
    inactive_statuses: &Vec<T>,
    active_statuses: &Vec<T>,
    generation_status: &GenerationStatus,
) -> Option<bool> {
    let transition = resolve_transition(old_status, new_status, inactive_statuses, active_statuses);

    if transition.is_some() {
        return transition;
    }

    let is_active = |status: &Option<(EntityStatus, T)>| match status {
        Some((EntityStatus::Active, status)) => active_statuses.contains(status),
        _ => false,
    };

    if is_active(old_status)
        && is_active(new_status)
        && matches!(
            generation_status,
            GenerationStatus::Pending | GenerationStatus::Outdated
        )
    {
        Some(true)
    } else {
        None
    }
}
