use dukupalembang_laravel::TaxRate;
use laravel::model::create;

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::Tier;
use crate::support::{NewTier, non_negative, normalize_text};

use super::Loyalty;

impl Loyalty {
    /// Creates a loyalty tier level.
    pub async fn create_tier(&self, input: NewTier) -> MarkisaResult<Tier> {
        let name = normalize_text(&input.name)?;
        let threshold = non_negative(input.threshold_points)?;
        let earn_bps = TaxRate::new(input.earn_bps)
            .map_err(|_| MarkisaError::InvalidRate(input.earn_bps))?
            .basis_points();

        if Tier::query().filter(Tier::name.eq(name.as_str())).exists().await? {
            return Err(MarkisaError::DuplicateKey { key: name });
        }

        Ok(create!(Tier {
            name,
            threshold_points: threshold,
            earn_bps,
            benefits: (input.benefits),
            active: true,
            ..
        })
        .await?)
    }
}
