

use num_bigint::BigUint;
use num_traits::One;

pub fn factorial_biguint(n: u32) -> Option<BigUint> {
    


    


    let mut acc = BigUint::one(); 
    
    // Умножаем его на примитивы (u32)
    // Это НЕ создает новые BigUint на каждом шаге, а просто расширяет 'acc'
    for i in 1..=n {
        acc *= i; 
    }

    Some(acc)
}


pub fn factorial(n: u128) -> Option<u128>{

    (1..=n).try_fold(1u128, |acc, x| acc.checked_mul(x))

}