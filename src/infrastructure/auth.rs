use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};

use crate::config::Config;
use crate::domain::user::service::{TokenClaims, TokenService};

#[derive(Debug, Clone)]
pub struct JwtService {
    secret: String,
    expiration_hours: i64,
}

impl JwtService {
    pub fn new(config: &Config) -> Self {
        Self {
            secret: config.jwt_secret.clone(),
            expiration_hours: config.jwt_expiration_hours,
        }
    }

    fn encoding_key(&self) -> EncodingKey {
        EncodingKey::from_secret(self.secret.as_bytes())
    }

    fn decoding_key(&self) -> DecodingKey {
        DecodingKey::from_secret(self.secret.as_bytes())
    }
}

impl TokenService for JwtService {
    fn generate_token(&self, user_id: &str, role: &str) -> Result<String, String> {
        let now = Utc::now();
        let exp = now + chrono::Duration::hours(self.expiration_hours);

        let claims = TokenClaims {
            sub: user_id.to_string(),
            role: role.to_string(),
            exp: exp.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        encode(&Header::default(), &claims, &self.encoding_key()).map_err(|e| e.to_string())
    }

    fn verify_token(&self, token: &str) -> Result<TokenClaims, String> {
        let token_data = decode::<TokenClaims>(token, &self.decoding_key(), &Validation::default())
            .map_err(|e| e.to_string())?;
        Ok(token_data.claims)
    }
}
