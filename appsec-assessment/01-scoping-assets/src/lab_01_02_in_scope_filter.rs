//! Lab 01-02 — In-scope asset filter
//!
//! **WHY:** Engagement worklists must exclude out-of-scope assets even if inventoried.
//! **WORKED EXAMPLE:** filter `in_scope == true` and optionally by owner.
//! **HARD MODE:** Wipe; rebuild scope filter + owner predicate.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_01_01_asset_inventory::Asset;

pub fn in_scope_assets(assets: &[Asset]) -> Vec<&Asset> {
    assets.iter().filter(|a| a.in_scope).collect()
}

pub fn in_scope_by_owner<'a>(assets: &'a [Asset], owner: &str) -> Vec<&'a Asset> {
    assets
        .iter()
        .filter(|a| a.in_scope && a.owner == owner)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::lab_01_01_asset_inventory::sample_inventory;
    use super::*;

    #[test]
    fn filters_out_of_scope() {
        let inv = sample_inventory();
        let scoped = in_scope_assets(&inv);
        assert_eq!(scoped.len(), 2);
        assert!(scoped.iter().all(|a| a.in_scope));
    }

    #[test]
    fn owner_platform() {
        let inv = sample_inventory();
        let plat = in_scope_by_owner(&inv, "platform");
        assert_eq!(plat.len(), 1);
        assert_eq!(plat[0].name, "customer-api");
    }
}
