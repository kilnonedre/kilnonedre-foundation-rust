use sea_orm::sea_query::Alias;

use crate::db_enum;

pub fn db_gender_type_enum() -> Alias {
    db_enum("gender_type")
}
