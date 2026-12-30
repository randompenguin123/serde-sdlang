macro_rules! ensure {
    ($boolean:expr) => {
        if !$boolean {
            return true;
        }
    };
}

macro_rules! assert {
    ($boolean:expr) => {
        if !$boolean {
            return false;
        }
    };
}

macro_rules! test {
    { $($name:ident($($argument:pat)*) { $($body:tt)* })* } => {
        #[cfg(test)]
        mod test {
            $(
                #[quickcheck_macros::quickcheck]
                fn $name($($argument)*) -> bool {
                    $($body)*
                    true
                }
            )*
        }
    };
}
