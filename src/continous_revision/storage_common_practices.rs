use std::io::Error;

pub fn a_great_int(trigger: bool) -> Option<u64>{
    let a_great_integer: Option<u64> = Some(1_000_000 + 7);
    let option_none = None;
    if trigger == false {
        return option_none;
    }
    a_great_integer
}

pub fn practice() -> Result<u64, Error>{
    let pure_option_to_result_conv = a_great_int(false).ok_or_else(|| Error::other("nothing error"));
    let int_one = a_great_int(false).ok_or_else(|| Error::other("nothing, just err"))?;
    let int_two = match pure_option_to_result_conv {
        Ok(pure_option_to_result_conv) => pure_option_to_result_conv,
        Err(err) => return Err(err.into()),
    };
    // The ? operator forces the function to return early with Err(From::from(e)), so the expression's error type must convert into the function's error type via From (identity conversion counts).
    assert_eq!(int_one, int_two);
    Ok(int_one)
}