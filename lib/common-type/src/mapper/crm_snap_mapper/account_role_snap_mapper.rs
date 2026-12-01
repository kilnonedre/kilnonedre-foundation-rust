use std::collections::HashMap;

use uuid::Uuid;

use crate::{
    to_common_snap, CrmAccountRoleModel, CrmAccountRoleSnap, CrmAggregateAccountRoleModel,
    CrmCompositeAccountRoleModel, CrmMerchantSnap,
};

pub fn model_to_snap(
    model: &CrmAccountRoleModel,
    merchant_snap_map: &HashMap<Uuid, CrmMerchantSnap>,
) -> CrmAccountRoleSnap {
    CrmAccountRoleSnap {
        name: model.name.clone(),
        code: model.code.clone(),
        meta: to_common_snap::model_to_common_snap(
            &model.id,
            &model.merchant_id,
            merchant_snap_map,
        ),
    }
}

pub fn batch_model_to_snap(
    models: &[CrmAccountRoleModel],
    merchant_snap_map: &HashMap<Uuid, CrmMerchantSnap>,
) -> Vec<CrmAccountRoleSnap> {
    models
        .iter()
        .map(|model| model_to_snap(model, merchant_snap_map))
        .collect()
}

pub fn composite_to_snap(model: &CrmCompositeAccountRoleModel) -> CrmAccountRoleSnap {
    CrmAccountRoleSnap {
        name: model.name.clone(),
        code: model.code.clone(),
        meta: to_common_snap::composite_to_common_snap(&model.id, &model.merchant),
    }
}

pub fn batch_composite_to_snap(models: &[CrmCompositeAccountRoleModel]) -> Vec<CrmAccountRoleSnap> {
    models.iter().map(composite_to_snap).collect()
}

pub fn aggregate_to_snap(model: &CrmAggregateAccountRoleModel) -> CrmAccountRoleSnap {
    CrmAccountRoleSnap {
        name: model.name.clone(),
        code: model.code.clone(),
        meta: to_common_snap::aggregate_to_common_snap(&model.id, &model.merchant),
    }
}

pub fn batch_aggregate_to_snap(models: &[CrmAggregateAccountRoleModel]) -> Vec<CrmAccountRoleSnap> {
    models.iter().map(aggregate_to_snap).collect()
}
