pub struct Household {
    pub unit: String,
    pub annual_income: u32,
    pub contract_rent: u32,
}

pub fn tenant_rent(annual_income: u32) -> u32 {
    annual_income * 30 / 100 / 12
}
