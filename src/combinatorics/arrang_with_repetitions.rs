use crate::combinatorics::factorial::*;
use crate::combinatorics::arrang_without_repetitions::combinaison;
pub fn arrangement_with_repetition(n: u128, m: u32) -> Option<u128> {
    // В Rust степень требует u32 для экспоненты
    n.checked_pow(m)
}

pub fn permutation_with_repetition(counts: Vec<u128>) -> Option<u128> {
    // k = сумма всех элементов (всего предметов)
    let k: u128 = counts.iter().sum();
    
    // Считаем числитель k!
    let numerator = factorial(k)?;
    
    // Считаем знаменатель (произведение факториалов)
    let mut denominator = 1u128;
    for &count in &counts {
        denominator = denominator.checked_mul(factorial(count)?)?;
    }
    
    // Делим
    Some(numerator / denominator)
}



pub fn combinaison_with_repetition(n: u128, m: u128) -> Option<u128> {
    if n == 0 { return None; } // Нельзя выбирать из пустоты
    
    // Формула сводится к обычному сочетанию из (n + m - 1) по m
    // C_bar(n, m) = C(n + m - 1, m)
    
    let upper_index = n.checked_add(m)?.checked_sub(1)?;
    
    combinaison(upper_index, m)
}