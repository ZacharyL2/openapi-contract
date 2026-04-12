use openapi_contract::api;

fn main() {
    let _req = api!(GET "/api/teams/my", id = &"abc");
}
