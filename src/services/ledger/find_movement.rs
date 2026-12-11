use super::prelude::*;

/// Find one movement by its primary key.
pub(crate) async fn find_movement(id: i64) -> laravel::Result<Option<Movement>> {
    Movement::query().filter(Movement::id.eq(id)).first().await
}
