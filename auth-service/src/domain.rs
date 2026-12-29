use subtle::ConstantTimeEq;

pub struct Client {
    pub id: String,
    pub secret: String,
}

impl Client {
    pub fn authenticates(&self, secret: &str) -> bool {
        !secret.is_empty() && self.secret.as_bytes().ct_eq(secret.as_bytes()).into()
    }
}
