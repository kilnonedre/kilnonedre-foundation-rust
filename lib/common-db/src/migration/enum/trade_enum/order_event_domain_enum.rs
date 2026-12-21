use sea_orm::sea_query::Alias;

use crate::db_enum;

pub fn db_order_event_domain_enum() -> Alias {
    db_enum("order_event_domain")
}
