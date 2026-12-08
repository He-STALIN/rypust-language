#![allow(unused)]
use std::{any::Any, sync::Arc};

use rypust::{error::{RUNTIME_ERR, TYPE_ERR}, raiseErr};

pub trait RypustType: Send + Sync {
    fn as_any(&self) -> &dyn Any;
    fn __add__(&self, other: &Self) -> Self where Self: Sized;
    fn __subtract__(&self, other: &Self) -> Self where Self: Sized;
    fn __multiple__(&self, other: &Self) -> Self where Self: Sized;
    fn __division__(&self, other: &Self) -> Self where Self: Sized;
    fn __mod__(&self, other: &Self) -> Self where Self: Sized;

    /// return value == other
    fn __eq__(&self, other: &dyn RypustType) -> bool;
    /// return value != other
    fn __noteq__(&self, other: &dyn RypustType) -> bool;
    /// return value < other
    fn __lessth__(&self, other: &Self) -> bool where Self: Sized;
    /// return value <= other
    fn __lesseq__(&self, other: &Self) -> bool where Self: Sized;
    /// return value > other
    fn __moreth__(&self, other: &Self) -> bool where Self: Sized;
    /// return value >= other
    fn __moreeq__(&self, other: &Self) -> bool where Self: Sized;
    
    /// convert value to the str
    fn to_str(&self) -> String;
    /// convert value to float
    fn to_float(&self) -> f64;
    /// convert value to int
    fn to_int(&self) -> i64;
    /// convert value to bool
    fn to_bool(&self) -> bool;
}
pub trait StringType: RypustType {
    fn __len__(&self) -> i64 where Self: Sized;
    fn strip(&self) -> String;
    fn lstrip(&self) -> String;
    fn rstrip(&self) -> String;
    fn split(&self, sep: &str) -> Vec<strType>;
    fn upper(&self) -> Self where Self: Sized;
    fn lower(&self) -> Self where Self: Sized;
}
pub trait ListType: RypustType {
    fn append(&mut self, item: Arc<dyn RypustType>);
    fn pop(&mut self) -> Option<Arc<dyn RypustType>>;
    fn insert(&mut self, index: usize, item: Arc<dyn RypustType>);
    fn remove(&mut self, index: usize) -> Option<Arc<dyn RypustType>>;
    fn __len__(&self) -> i64;
    fn __getitem__(&self, index: i64) -> Option<Arc<dyn RypustType>>;
    fn __setitem__(&mut self, index: i64, value: Arc<dyn RypustType>);
    fn __contains__(&self, value: &dyn RypustType) -> bool;
    fn extend(&mut self, other: &Vec<Arc<dyn RypustType>>);
    fn clear(&mut self);
    fn index(&self, value: &dyn RypustType) -> Option<usize>;
    fn reverse(&mut self);
    fn sort(&mut self);
}

/// int type for RYPUST language
#[derive(Debug)]
pub struct intType {
    pub value: i64
}

impl RypustType for intType {
    fn as_any(&self) -> &dyn Any {
        self
    }
    /// Return self + value
    /// # example
    /// ```rust
    /// let first = intType { value: 14 }
    /// let second = intType { value: 2 }
    /// println!(first.__add__(second))
    /// ```
    /// ==> 16
    fn __add__(&self, other: &intType) -> intType {
        return intType { value: self.value + other.value };
    }

    /// Return self - value
    /// # example
    /// ```rust
    /// let first = intType { value: 12 }
    /// let second = intType { value: 10 }
    /// println!(first.__subtract__(second))
    /// ```
    /// ==> 2
    fn __subtract__(&self, other: &intType) -> intType {
        return intType { value: self.value - other.value };
    }

    /// return self * value
    /// # example
    /// ```rust
    /// let first = intType { value: 3 }
    /// let second = intType { value: 8 }
    /// println!(first.__multiple__(second))
    /// ```
    /// ==> 24
    fn __multiple__(&self, other: &intType) -> intType {
        return intType { value: self.value * other.value };
    }

    /// return self / value
    /// # example
    /// ```rust
    /// let first = intType { value: 14 }
    /// let second = intType { value: 2 }
    /// println!(first.__division__(second))
    /// ```
    /// ==> 7
    fn __division__(&self, other: &intType) -> intType {
        return intType { value: self.value / other.value };
    }

    /// return self % other
    /// # example
    /// ```rust
    /// let first = intType { value: 14 }
    /// let second = intType { value: 2 }
    /// println!(first.__mod__(second))
    /// ```
    /// ==> 0
    fn __mod__(&self, other: &intType) -> intType {
        return intType { value: self.value % other.value };
    }

    fn to_str(&self) -> String {
        return self.value.to_string();
    }

    fn to_bool(&self) -> bool {
        if self.value >= 1 {
            return true
        } else {
            return false
        }
    }

    fn to_float(&self) -> f64 {
        return self.value as f64
    }

    fn to_int(&self) -> i64 {
        return self.value
    }

    // * Region operation

    fn __eq__(&self, other: &dyn RypustType) -> bool {
        if let Some(other_int) = other.as_any().downcast_ref::<intType>() {
            return self.value == other_int.value;
        } else {
            return false;
        }
    }

    fn __noteq__(&self, other: &dyn RypustType) -> bool {
        if let Some(other_int) = other.as_any().downcast_ref::<intType>() {
            return self.value != other_int.value;
        } else {
            return true;
        }
    }

    fn __lessth__(&self, other: &intType) -> bool {
        return self.value < other.value;
    }

    fn __lesseq__(&self, other: &intType) -> bool {
        return self.value <= other.value;
    }

    fn __moreth__(&self, other: &intType) -> bool {
        return self.value > other.value;
    }

    fn __moreeq__(&self, other: &intType) -> bool {
        return self.value >= other.value;
    }
}

/// str type for RYPUST language
#[derive(Debug)]
pub struct strType {
    pub value: String
}

impl RypustType for strType {
    fn as_any(&self) -> &dyn Any {
        self
    }

    /// Return self + value
    /// # example
    /// ```rust
    /// let first = strType { value: "string1" }
    /// let second = intType { value: "string2" }
    /// println!(first.__add__(second))
    /// ```
    /// ==> string1string2
    fn __add__(&self, other: &strType) -> strType where Self: Sized {
        return strType { value: self.value.clone() + &other.value }
    }

    /// Return self / value
    /// # example
    /// ```rust
    /// let first = strType { value: "string1" }
    /// let second = strType { value: "string2" }
    /// println!(first.__add__(second))
    /// ```
    /// ==> string1/string2
    fn __division__(&self, other: &strType) -> Self where Self: Sized {
        return strType { value: self.value.clone() + "/" + &other.value }
    }

    fn __subtract__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'str' does not support subtract");
    }

    fn __mod__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'str' does not not support mod");
    }

    fn __multiple__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'str' does not support multiple");
    }

    fn to_str(&self) -> String {
        return self.value.clone();
    }

    fn to_bool(&self) -> bool {
        match self.value.parse::<bool>() {
            Ok(b) => {
                return b
            },
            Err(_) => {raiseErr!(RUNTIME_ERR, "Cannot convert to 'bool': str contains other symbols");}
        }
    }

    fn to_float(&self) -> f64 {
        match self.value.parse::<f64>() {
            Ok(float) => {return float},
            Err(_) => {raiseErr!(RUNTIME_ERR, "Cannot convert to 'float': string contains other symbols");}
        }
    }

    fn to_int(&self) -> i64 {
        match self.value.parse::<i64>() {
            Ok(int) => return int,
            Err(_) => {raiseErr!(RUNTIME_ERR, "Cannot convert to 'int': string contains other symbols");}
        }
    }

    fn __eq__(&self, other: &dyn RypustType) -> bool {
        if let Some(string) = other.as_any().downcast_ref::<strType>() {
            return self.value == string.value;
        } else {
            return false;
        }
    }

    fn __noteq__(&self, other: &dyn RypustType) -> bool {
        if let Some(string) = other.as_any().downcast_ref::<strType>() {
            return self.value != string.value;
        } else {
            return true
        }
    }

    fn __lesseq__(&self, other: &strType) -> bool where Self: Sized {
        return self.value <= other.value;
    }

    fn __lessth__(&self, other: &strType) -> bool where Self: Sized {
        return self.value < other.value;
    }

    fn __moreeq__(&self, other: &strType) -> bool where Self: Sized {
        return self.value >= other.value;
    }

    fn __moreth__(&self, other: &Self) -> bool where Self: Sized {
        return self.value > other.value;
    }
}
impl StringType for strType {
    /// return the len of string
    fn __len__(&self) -> i64 {
        return self.value.len() as i64;
    }

    /// return string slice without whitespaces
    fn strip(&self) -> String {
        return self.value.trim().to_string();
    }

    /// strip the left part of string
    fn lstrip(&self) -> String {
        return self.value.trim_start().to_string();
    }

    /// strip the right part of string
    fn rstrip(&self) -> String {
        return self.value.trim_end().to_string();
    }

    /// split the string by sep
    fn split(&self, sep: &str) -> Vec<strType> {
        return self.value.split(sep).map(|s| strType { value: s.to_string() }).collect();
    }

    /// return the copy of string converted to uppercase
    fn upper(&self) -> strType where Self: Sized {
        return strType { value: self.value.to_uppercase() }
    }

    /// return the copy of string converted to lowercase
    fn lower(&self) -> strType where Self: Sized {
        return strType { value: self.value.to_lowercase() }
    }
}

/// bool type for RYPUST language
#[derive(Debug)]
pub struct boolType {
    pub value: bool
}

impl RypustType for boolType {
    fn as_any(&self) -> &dyn Any {
        self
    }

    ///! __add__, __division__, __multiple__, __subtract__, __mod__ - not support for skip non-obvious errors
    fn __add__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(TYPE_ERR, "Type 'bool' unsupport operand '+'");
    }
    fn __division__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'bool' unsupport operand '/'");
    }
    fn __multiple__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'bool' unsupport operand '*'");
    }
    fn __subtract__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'bool' unsupport operand '-'");
    }
    fn __mod__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'bool' unsupport operand '%'");
    }


    fn to_bool(&self) -> bool {
        return self.value
    }

    fn to_float(&self) -> f64 {
        return self.to_int() as f64
    }

    fn to_int(&self) -> i64 {
        return self.value as i64
    }

    fn to_str(&self) -> String {
        return self.value.to_string()
    }

    fn __eq__(&self, other: &dyn RypustType) -> bool {
        if let Some(b) = other.as_any().downcast_ref::<boolType>() {
            return self.value == b.value
        } else if let Some(int) = other.as_any().downcast_ref::<intType>() {
            if int.value == 1 {
                return true
            } else {
                return false
            }
        } else {
            return false
        }
    }

    fn __noteq__(&self, other: &dyn RypustType) -> bool {
        if let Some(b) = other.as_any().downcast_ref::<boolType>() {
            return self.value != b.value
        } else if let Some(int) = other.as_any().downcast_ref::<intType>() {
            if int.value == 1 {
                return false
            } else {
                return true
            }
        } else {
            return true
        }
    }

    fn __lesseq__(&self, other: &Self) -> bool where Self: Sized {
        return self.value <= other.value
    }

    fn __lessth__(&self, other: &Self) -> bool where Self: Sized {
        return self.value < other.value
    }

    fn __moreeq__(&self, other: &Self) -> bool where Self: Sized {
        return self.value >= other.value
    }

    fn __moreth__(&self, other: &Self) -> bool where Self: Sized {
        return self.value > other.value;
    }
}

#[derive(Debug)]
pub struct floatType {
    pub value: f64
}

impl RypustType for floatType {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn __add__(&self, other: &Self) -> Self where Self: Sized {
        floatType { value: self.value + other.value }
    }

    fn __subtract__(&self, other: &Self) -> Self where Self: Sized {
        floatType { value: self.value - other.value }
    }

    fn __multiple__(&self, other: &Self) -> Self where Self: Sized {
        floatType { value: self.value * other.value }
    }

    fn __division__(&self, other: &Self) -> Self where Self: Sized {
        floatType { value: self.value / other.value }
    }

    fn __mod__(&self, other: &Self) -> Self where Self: Sized {
        floatType { value: self.value % other.value }
    }

    fn to_bool(&self) -> bool {
        if self.value > 0.0 {
            true
        } else {
            false
        }
    }

    fn to_float(&self) -> f64 {
        self.value
    }

    fn to_int(&self) -> i64 {
        self.value as i64
    }

    fn to_str(&self) -> String {
        self.value.to_string()
    }


    fn __eq__(&self, other: &dyn RypustType) -> bool {
        if let Some(float) = other.as_any().downcast_ref::<floatType>() {
            return self.value == float.value
        } else if let Some(int) = other.as_any().downcast_ref::<intType>() {
            return self.value == int.to_float()
        } else {
            false
        }
    }

    fn __noteq__(&self, other: &dyn RypustType) -> bool {
        if let Some(float) = other.as_any().downcast_ref::<floatType>() {
            return self.value != float.value
        } else if let Some(int) = other.as_any().downcast_ref::<intType>() {
            return self.value != int.to_float()
        } else {
            true
        }
    }

    fn __lessth__(&self, other: &Self) -> bool where Self: Sized {
        self.value < other.value
    }

    fn __lesseq__(&self, other: &Self) -> bool where Self: Sized {
        self.value <= other.value
    }

    fn __moreth__(&self, other: &Self) -> bool where Self: Sized {
        self.value > other.value
    }

    fn __moreeq__(&self, other: &Self) -> bool where Self: Sized {
        self.value >= other.value
    }
}

pub struct listType {
    pub value: Vec<Box<dyn RypustType>>
}

impl RypustType for listType {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn to_bool(&self) -> bool {
        if self.value.len() > 0 {
            true
        } else {
            false
        }
    }

    fn to_float(&self) -> f64 {
        raiseErr!(TYPE_ERR, "Cannot convert 'list' to 'float'");
    }

    fn to_int(&self) -> i64 {
        raiseErr!(TYPE_ERR, "Cannot convert 'list' to 'int'");
    }

    fn to_str(&self) -> String {
        let result = self.value
            .iter()
            .map(|item| item.to_str())
            .collect::<Vec<_>>()
            .join(", ");

        return "[".to_string() + &result + &"]".to_string()
    }

    fn __add__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Unsupported operand '+' for list");
    }

    fn __division__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'list' does not support operand '/'");
    }
    
    fn __subtract__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'list' does not support operand '-'");
    }

    fn __multiple__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'list' does not support operand '*'");
    }

    fn __mod__(&self, other: &Self) -> Self where Self: Sized {
        raiseErr!(RUNTIME_ERR, "Type 'list' does not support operand '%'");
    }

    fn __eq__(&self, other: &dyn RypustType) -> bool {
        // if let Some(list) = other.as_any().downcast_ref::<listType>() {
        //     self.value == list.value
        // } else {
        //     false
        // }
        false
    }

    fn __noteq__(&self, other: &dyn RypustType) -> bool {
        true
    }

    fn __lesseq__(&self, other: &Self) -> bool where Self: Sized {
        false
    }

    fn __lessth__(&self, other: &Self) -> bool where Self: Sized {
        false
    }

    fn __moreeq__(&self, other: &Self) -> bool where Self: Sized {
        false
    }

    fn __moreth__(&self, other: &Self) -> bool where Self: Sized {
        false
    }
}

