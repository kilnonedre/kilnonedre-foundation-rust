mod convert;
mod r#enum;
mod mapper;
mod model;
mod snapshot;
mod util;

pub use mapper::{
    common_snap_mapper::{
        to_common_audit_resp::{to_common_audit_base_resp, to_common_audit_resp},
        to_common_record_resp::{to_common_base_record_resp, to_common_record_resp},
        to_common_resp::{to_common_base_resp, to_common_resp},
        to_common_snap,
    },
    crm_snap_mapper::{account_role_snap_mapper, account_snap_mapper, merchant_snap_mapper},
    geo_snap_mapper::location_snap_mapper,
};
pub use model::{
    common_model::{
        audit_diff_resp::{AuditDiffResp, AuditFieldChangeResp},
        common_audit_resp::{CommonAuditResp, HasAuditMeta},
        common_merchant_scoped::CommonMerchantScoped,
        common_record_resp::{CommonBaseRecordResp, CommonRecordResp},
        common_resp::{CommonBaseResp, CommonResp},
        operation_meta_model::{
            AggregateOperationMetaModel, CompositeOperationMetaModel, OperationMetaModel,
        },
        operator_context::OperatorContext,
        page_req::PageReq,
        response_list_t::{PageInfo, ResponseListT},
        response_t::{ListResp, ResponseT},
    },
    crm_model::{
        account_model::{CrmAccountModel, CrmAggregateAccountModel, CrmCompositeAccountModel},
        account_role_model::{
            CrmAccountRoleModel, CrmAggregateAccountRoleModel, CrmCompositeAccountRoleModel,
        },
        merchant_model::{CrmAggregateMerchantModel, CrmCompositeMerchantModel, CrmMerchantModel},
        role_model::{CrmAggregateRoleModel, CrmCompositeRoleModel, CrmRoleModel},
    },
    geo_model::location_model::{
        GeoAggregateLocationModel, GeoCompositeLocationModel, GeoLocationModel, GeoLocationReq,
    },
};
pub use r#enum::{
    common_enum::{
        audit_status::AuditStatus, entity_status::*, gender_type::*, generation_status::*,
        operator_type::*, order_type::*,
    },
    geo_enum::map_provider::*,
    workflow_enum::{
        approval_action_status::ApprovalActionStatus, approval_status::*,
        assignee_type::AssigneeType, instance_status::*, task_action::*, task_status::TaskStatus,
    },
};
pub use snapshot::{
    common_snap::CommonSnap,
    crm_snap::{
        account_role_snap::CrmAccountRoleSnap, account_snap::CrmAccountSnap,
        merchant_snap::CrmMerchantSnap,
    },
    geo_snap::location_snap::GeoLocationSnap,
};
pub use util::{
    http_request::{
        extract_client_ip, get_device_id, get_header_ua, get_operator_context, get_x_merchant_id,
        get_x_operator_type, get_x_user_id,
    },
    lookup::{
        batch_lookup_optional, batch_lookup_required, lookup_optional, lookup_required,
        lookup_slice_optional, lookup_slice_required, lookup_vec_optional, lookup_vec_required,
    },
};
