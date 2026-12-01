mod remote;

pub use remote::{
    crm_remote::{account_remote, consumer_profile_remote, merchant_remote, seller_profile_remote},
    geo_remote::location_remote,
    workflow_remote::process_remote,
};

pub mod mapper;
pub mod scheduler;
