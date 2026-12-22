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
        audit_status::AuditStatus,
        entity_status::EntityStatus,
        gender_type::{
            grpc_to_gender_type, grpc_to_gender_type_opt, grpc_to_grpc_gender_type,
            grpc_to_grpc_gender_type_opt, svc_to_gender_type, svc_to_gender_type_opt,
            svc_to_grpc_gender_type, svc_to_grpc_gender_type_opt, GenderType,
        },
        generation_status::{
            grpc_to_generation_status, grpc_to_grpc_generation_status, svc_to_generation_status,
            svc_to_grpc_generation_status, GenerationStatus,
        },
        operator_type::{
            grpc_to_grpc_operator_type, grpc_to_operator_type, svc_to_grpc_operator_type,
            svc_to_operator_type, OperatorType,
        },
        order_type::OrderType,
    },
    geo_enum::map_provider::{
        grpc_to_grpc_map_provider, grpc_to_map_provider, svc_to_grpc_map_provider,
        svc_to_map_provider, MapProvider,
    },
    workflow_enum::{
        approval_action_status::ApprovalActionStatus,
        approval_status::{
            grpc_to_approval_status, grpc_to_grpc_approval_status, svc_to_approval_status,
            svc_to_grpc_approval_status, ApprovalStatus,
        },
        assignee_type::AssigneeType,
        instance_status::{
            grpc_to_grpc_instance_status, grpc_to_instance_status, svc_to_grpc_instance_status,
            svc_to_instance_status, InstanceStatus,
        },
        task_action::{
            grpc_to_grpc_task_action, grpc_to_task_action, svc_to_grpc_task_action,
            svc_to_task_action, TaskAction,
        },
        task_status::TaskStatus,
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
