




pub fn permutation(m: u128) -> Option<u128>{
    
    
    return  (1..=m).try_fold(1u128, |acc, x| acc.checked_mul(x));


}




pub fn arrangement(n: u128, m: u128) -> Option<u128> {


    if n < m{
        return None;
    }
    if m == 0{
        return Some(1);
    }


    ((n - m + 1)..=n).try_fold(1u128, |acc, x| acc.checked_mul(x))

}

pub fn combinaison(n: u128, m: u128) -> Option<u128> {
    if m > n {
        return None;
    }
    if m == 0 || m == n {
        return Some(1);
    }
    
    // Оптимизация: C(n, m) == C(n, n-m). 
    // Если мы выбираем 98 из 100, проще выбрать 2, которых НЕ берем.
    let k = if m > n / 2 { n - m } else { m };
    
    let mut result = 1u128;
    

    for i in 1..=k {
 
        match result.checked_mul(n - i + 1) {
            Some(res) => result = res / i,
            None => return None, // Переполнение
        }
    }
    
    Some(result)
}