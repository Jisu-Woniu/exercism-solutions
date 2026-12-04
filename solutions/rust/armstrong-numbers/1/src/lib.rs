pub fn is_armstrong_number(num: u32) -> bool {
    if num == 0 {
        return true;
    }
    let n_digits = num.ilog10() + 1;
    let mut num1 = num;
    let mut sum = 0;
    while num1 != 0 {
        if sum > num {
            return false;
        }
        let (pow, of) = (num1 % 10).overflowing_pow(n_digits);
        if of {
            return false;
        }
        sum = match sum.checked_add(pow) {
            Some(s) => s,
            None => {
                return false;
            }
        };
        num1 /= 10;
    }
    num == sum
}
