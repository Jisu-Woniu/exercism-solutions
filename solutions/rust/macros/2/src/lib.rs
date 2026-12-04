// pub use std::collections::HashMap;

#[macro_export]
macro_rules! hashmap {
    (@unit $_tt:tt) => { () };
    (@count $($e:expr),*) => { <[()]>::len(&[$($crate::hashmap!(@unit $e)),*]) };

    ($($key:expr => $value:expr,)+) => {
        $crate::hashmap!($($key => $value),+)
    };

    ($($key:expr => $value:expr),*) => {
        {
            let mut _map = ::std::collections::HashMap::with_capacity($crate::hashmap!(@count $($key),*));
            $(
                _map.insert($key, $value);
            )*
            _map
        }
    };
}
