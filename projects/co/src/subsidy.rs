
pub fn calculate_subsidy(contract_rent: u32, tenant_rent: u32) -> u32 {
    contract_rent.saturating_sub(tenant_rent)
}
