use co::{Household, tenant_rent, calculate_subsidy};

fn main() {
    let households = [
        Household { unit: String::from("101"), annual_income: 18_000, contract_rent: 1_200 },
        Household { unit: String::from("102"), annual_income: 32_400, contract_rent: 1_350 },
        Household { unit: String::from("201"), annual_income: 60_000, contract_rent: 1_350 },
    ];

    for household in &households {
        let tenant = tenant_rent(household.annual_income);
        let hap = calculate_subsidy(household.contract_rent, tenant);
        println!("Unit {}: tenant pays ${tenant}, subsidy ${hap}", household.unit, tenant=tenant, hap=hap);
    }
}
