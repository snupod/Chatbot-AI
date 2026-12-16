//! Model order produk AI (tabel `orders`; lama `ai_orders` di monolit LMS).

use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "orders")]
pub struct Order {
    pub id: u64,
    pub user_id: u64,
    pub product_id: String,
    pub product_label: String,
    pub product_kind: String,
    pub product_amount: i64,
    pub order_id: String,
    pub gross_amount: i64,
    #[default]
    pub status: String,
    #[default]
    pub snap_token: String,
    #[default]
    pub redirect_url: String,
    #[default]
    pub payment_type: String,
    pub webhook_payload: Option<Json<serde_json::Value>>,
    pub settled_at: Option<Timestamp>,
    #[default]
    pub fulfillment_pending: bool,
    pub fulfillment_lease: Option<String>,
    pub fulfillment_lease_until: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
