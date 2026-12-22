use kilnonedre_common_grpc::geo::GrpcGeoLocationResponse;
use kilnonedre_common_misc::util::string_to_uuid::svc_parse_uuid;
use kilnonedre_common_type::{
    svc_to_map_provider, GeoAggregateLocationModel, GeoCompositeLocationModel, GeoLocationModel,
    GeoLocationSnap, MapProvider,
};
use kilnonedre_common_web::ApiError;
use uuid::Uuid;

fn extract_base(grpc_model: &GrpcGeoLocationResponse) -> Result<(Uuid, MapProvider), ApiError> {
    let id = svc_parse_uuid(&grpc_model.id)?;
    let map_provider = svc_to_map_provider(&grpc_model.map_provider)?;

    Ok((id, map_provider))
}

pub fn grpc_to_aggregate(
    grpc_model: &GrpcGeoLocationResponse,
) -> Result<GeoAggregateLocationModel, ApiError> {
    let (id, map_provider) = extract_base(grpc_model)?;

    let result = GeoAggregateLocationModel {
        id,
        base: GeoLocationModel {
            province: grpc_model.province.clone(),
            city: grpc_model.city.clone(),
            district: grpc_model.district.clone(),
            ad_code: grpc_model.ad_code.clone(),
            address: grpc_model.address.clone(),
            latitude: grpc_model.latitude,
            longitude: grpc_model.longitude,
            poi_id: grpc_model.poi_id.clone(),
            poi_name: grpc_model.poi_name.clone(),
            map_provider,
        },
    };

    Ok(result)
}

pub fn grpc_to_composite(
    grpc_model: &GrpcGeoLocationResponse,
) -> Result<GeoCompositeLocationModel, ApiError> {
    let (id, map_provider) = extract_base(grpc_model)?;

    let result = GeoCompositeLocationModel {
        id,
        base: GeoLocationModel {
            province: grpc_model.province.clone(),
            city: grpc_model.city.clone(),
            district: grpc_model.district.clone(),
            ad_code: grpc_model.ad_code.clone(),
            address: grpc_model.address.clone(),
            latitude: grpc_model.latitude,
            longitude: grpc_model.longitude,
            poi_id: grpc_model.poi_id.clone(),
            poi_name: grpc_model.poi_name.clone(),
            map_provider,
        },
    };

    Ok(result)
}

pub fn grpc_to_snap(grpc_model: &GrpcGeoLocationResponse) -> Result<GeoLocationSnap, ApiError> {
    let (id, map_provider) = extract_base(grpc_model)?;

    let result = GeoLocationSnap {
        id,
        province: grpc_model.province.clone(),
        city: grpc_model.city.clone(),
        district: grpc_model.district.clone(),
        ad_code: grpc_model.ad_code.clone(),
        address: grpc_model.address.clone(),
        latitude: grpc_model.latitude,
        longitude: grpc_model.longitude,
        poi_id: grpc_model.poi_id.clone(),
        poi_name: grpc_model.poi_name.clone(),
        map_provider,
    };

    Ok(result)
}
