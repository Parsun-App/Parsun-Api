use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::platform::auth::user::domain::entity::user::User;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::domain::valueobjects::user_profile::Address;

#[derive(Debug, db::FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    user_name: String,
    password_hash: String,
    role: String,
    active: bool,
    email_verified: bool,
    first_name: String,
    last_name: String,
    #[db(json)]
    address: Option<Address>,
    phone: Option<String>,
    role_id: Uuid,
    department_id: Option<Uuid>,
    role_name: Option<String>,
    department_name: Option<String>,
    created_at: String,
    updated_at: String,
    photo_path: Option<String>,
}

impl UserRow {
    fn into_domain(self) -> User {
        User {
            id: self.id,
            email: self.email,
            user_name: self.user_name,
            password_hash: self.password_hash,
            role: self.role,
            active: self.active,
            email_verified: self.email_verified,
            first_name: self.first_name,
            last_name: self.last_name,
            address: self.address,
            phone: self.phone,
            role_id: self.role_id,
            department_id: self.department_id,
            role_name: self.role_name,
            department_name: self.department_name,
            created_at: self.created_at,
            updated_at: self.updated_at,
            photo_path: self.photo_path,
        }
    }
}

const SELECT_USER: &str = "SELECT u.id, u.email, u.user_name, u.password_hash, u.role,
        u.active, u.email_verified, u.first_name, u.last_name, u.address, u.phone,
        u.role_id, u.department_id, r.name AS role_name, d.name AS department_name,
        to_char(u.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
        to_char(u.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
        u.photo_path
    FROM users u
    LEFT JOIN auth_roles r ON r.id = u.role_id
    LEFT JOIN auth_departments d ON d.id = u.department_id";

#[derive(Debug, Clone, Default)]
pub struct PostgresUserRepository;

impl PostgresUserRepository {
    pub fn new() -> Self {
        Self
    }

    fn address_json(address: &Option<Address>) -> Option<serde_json::Value> {
        address
            .as_ref()
            .map(|value| serde_json::to_value(value).unwrap_or(serde_json::Value::Null))
    }

    async fn load(&self, id: Uuid) -> laravel::Result<Option<User>> {
        let row: Option<UserRow> = db::query!(
            "SELECT u.id, u.email, u.user_name, u.password_hash, u.role,
                    u.active, u.email_verified, u.first_name, u.last_name, u.address, u.phone,
                    u.role_id, u.department_id, r.name AS role_name, d.name AS department_name,
                    to_char(u.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(u.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                    u.photo_path
             FROM users u
             LEFT JOIN auth_roles r ON r.id = u.role_id
             LEFT JOIN auth_departments d ON d.id = u.department_id
             WHERE u.id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(UserRow::into_domain))
    }
}

impl UserRepository for PostgresUserRepository {
    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<User>> {
        self.load(id).await
    }

    async fn find_by_email(&self, email: &str) -> laravel::Result<Option<User>> {
        let row: Option<UserRow> = db::query!(
            "SELECT u.id, u.email, u.user_name, u.password_hash, u.role,
                    u.active, u.email_verified, u.first_name, u.last_name, u.address, u.phone,
                    u.role_id, u.department_id, r.name AS role_name, d.name AS department_name,
                    to_char(u.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(u.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                    u.photo_path
             FROM users u
             LEFT JOIN auth_roles r ON r.id = u.role_id
             LEFT JOIN auth_departments d ON d.id = u.department_id
             WHERE lower(u.email) = lower({email})"
        )
        .select_one_as()
        .await?;
        Ok(row.map(UserRow::into_domain))
    }

    async fn exists_by_email(&self, email: &str) -> laravel::Result<bool> {
        let count: i64 = db::query!("SELECT COUNT(*) FROM users WHERE lower(email) = lower({email})")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    async fn save(&self, user: &User, create: bool) -> laravel::Result<User> {
        let id = user.id;
        let email = user.email.clone();
        let user_name = user.user_name.clone();
        let password_hash = user.password_hash.clone();
        let role = user.role.clone();
        let active = user.active;
        let email_verified = user.email_verified;
        let first_name = user.first_name.clone();
        let last_name = user.last_name.clone();
        let address = Self::address_json(&user.address);
        let phone = user.phone.clone();
        let role_id = user.role_id;
        let department_id = user.department_id;
        let photo_path = user.photo_path.clone();
        if create {
            db::query!(
                "INSERT INTO users
                    (id, email, user_name, password_hash, role, active, email_verified,
                     created_at, updated_at, first_name, last_name, address, role_id,
                     department_id, phone, photo_path)
                 VALUES
                    ({id}, {email}, {user_name}, {password_hash}, {role}, {active}, {email_verified},
                     CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, {first_name}, {last_name}, {address}, {role_id},
                     {department_id}, {phone}, {photo_path})"
            )
            .insert()
            .await?;
        } else {
            db::query!(
                "UPDATE users SET
                    email = {email}, user_name = {user_name}, password_hash = {password_hash},
                    role = {role}, active = {active}, email_verified = {email_verified},
                    first_name = {first_name}, last_name = {last_name}, address = {address},
                    phone = {phone}, role_id = {role_id}, department_id = {department_id},
                    photo_path = {photo_path}, updated_at = CURRENT_TIMESTAMP
                 WHERE id = {id}"
            )
            .update()
            .await?;
        }
        self.load(id)
            .await?
            .ok_or_else(|| laravel::abort_with(500, "Unable to load user"))
    }

    async fn delete(&self, id: Uuid) -> laravel::Result<()> {
        db::query!("DELETE FROM users WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn has_associated_records(&self, id: Uuid) -> laravel::Result<bool> {
        Ok(!self.find_ids_with_associated_records(&[id]).await?.is_empty())
    }

    async fn find_ids_with_associated_records(&self, ids: &[Uuid]) -> laravel::Result<Vec<Uuid>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids = ids.to_vec();
        let rows: Vec<Uuid> = db::query!(
            "SELECT u.id FROM users u WHERE u.id IN ({...ids}) AND (
                EXISTS (SELECT 1 FROM orders o WHERE o.created_by = u.id)
                OR EXISTS (SELECT 1 FROM invoices i WHERE i.created_by = u.id)
                OR EXISTS (SELECT 1 FROM quotes q WHERE q.created_by = u.id)
                OR EXISTS (SELECT 1 FROM payments p WHERE p.created_by = u.id)
                OR EXISTS (SELECT 1 FROM returns r WHERE r.created_by = u.id)
                OR EXISTS (SELECT 1 FROM credit_notes cn WHERE cn.created_by = u.id)
                OR EXISTS (SELECT 1 FROM debit_notes dn WHERE dn.created_by = u.id)
                OR EXISTS (SELECT 1 FROM balance_transactions bt WHERE bt.created_by = u.id)
                OR EXISTS (SELECT 1 FROM purchases pch WHERE pch.created_by = u.id)
            )"
        )
        .select_as::<Uuid>()
        .await?;
        Ok(rows)
    }

    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        role_id: Option<Uuid>,
        active: Option<bool>,
        exclude_id: Option<Uuid>,
        page: i64,
        size: i64,
        order_by: &str,
        order_dir: &str,
    ) -> laravel::Result<(Vec<User>, i64)> {
        let search = search.map(str::to_owned);
        let search_order = if search.is_some() {
            "CASE WHEN u.user_name ILIKE $1 || '%' OR u.email ILIKE $1 || '%' THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let where_sql =
            "WHERE ($1::text IS NULL OR u.user_name ILIKE '%' || $1 || '%' OR u.email ILIKE '%' || $1 || '%')
            AND ($2::uuid IS NULL OR u.role_id = $2)
            AND ($3::boolean IS NULL OR u.active = $3)
            AND ($4::uuid IS NULL OR u.id <> $4)";
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM users u {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(role_id)
            .bind(active)
            .bind(exclude_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let column = match order_by {
            "email" => "u.email",
            "roleName" => "r.name",
            "firstName" => "u.first_name",
            "lastName" => "u.last_name",
            "createdAt" => "u.created_at",
            _ => "u.user_name",
        };
        let direction = if order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        let offset = page * size;
        let rows_sql =
            format!("{SELECT_USER} {where_sql} ORDER BY {search_order}{column} {direction} LIMIT $5 OFFSET $6");
        let rows: Vec<UserRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(role_id)
            .bind(active)
            .bind(exclude_id)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        Ok((rows.into_iter().map(UserRow::into_domain).collect(), total))
    }

    async fn update_photo(&self, id: Uuid, photo_path: Option<&str>) -> laravel::Result<()> {
        let photo_path = photo_path.map(str::to_owned);
        db::query!("UPDATE users SET photo_path = {photo_path}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }
}
