use openapi_contract::{api, generate_types};

generate_types!("openapi-spec.json");

fn main() {
    // Verify generated types exist and have correct fields
    let _profile = UserProfile {
        id: "1".into(),
        name: Some("Alice".into()),
        email: "a@b.com".into(),
    };

    let _member = TeamMember {
        user_id: "u1".into(),
        name: Some("Bob".into()),
        email: "b@b.com".into(),
        image: None,
        role: "admin".into(),
        joined_at: "2024-01-01".into(),
    };

    let _team = Team {
        id: "t1".into(),
        name: "My Team".into(),
        owner_id: "u1".into(),
        max_seats: 10,
        github_org: None,
        created_at: "2024-01-01".into(),
    };

    let _role = TeamRole::Admin;
    let _status = ItemStatus::Active;

    // Verify api! macro compiles for GET without params
    let _req = api!(GET "/api/auth/profile");

    // Verify api! macro compiles for GET with path params
    let team_id = "abc";
    let _req = api!(GET "/api/teams/{id}/members", id = &team_id);

    // Verify api! macro compiles for POST with body
    let invite = InviteInput {
        email: "test@test.com".into(),
        role: None,
    };
    let _req = api!(POST "/api/teams/{id}/invite", id = &team_id, body = &invite);

    // Verify api! macro compiles for DELETE with multi params
    let uid = "user1";
    let _req = api!(DELETE "/api/teams/{id}/members/{userId}", id = &team_id, userId = &uid);

    // Verify api! macro compiles for PUT with body
    let _req = api!(PUT "/api/teams/{id}/members/{userId}/role",
        id = &team_id, userId = &uid,
        body = &serde_json::json!({"role": "admin"})
    );

    // Verify api! macro compiles for PATCH
    let _req = api!(PATCH "/api/items/{id}", id = &"item1",
        body = &serde_json::json!({"name": "new"})
    );

    // Verify api! macro compiles for GET with query params
    let _req = api!(GET "/api/users", query = { limit: 10, offset: 0 });

    // Verify SSE endpoint compiles
    let _req = api!(GET "/api/sse", query = { deviceId: "dev1" });
}
