use sea_orm::sea_query::Alias;

use crate::db_enum;

pub fn db_generation_status_enum() -> Alias {
    db_enum("generation_status")
}
