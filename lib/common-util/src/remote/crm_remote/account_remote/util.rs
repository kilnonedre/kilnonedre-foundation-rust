use std::collections::HashSet;

use kilnonedre_common_grpc::crm::GrpcCrmAccountResponse;
use kilnonedre_common_misc::util::string_to_uuid::svc_parse_uuid;
use kilnonedre_common_web::ApiError;
use uuid::Uuid;

pub fn load_dependencies(models: &Vec<GrpcCrmAccountResponse>) -> Result<HashSet<Uuid>, ApiError> {
    let mut merchant_id_set = HashSet::new();
    for model in models {
        let merchant_id = svc_parse_uuid(&model.merchant_id)?;
        merchant_id_set.insert(merchant_id);
    }
    Ok(merchant_id_set)
}
