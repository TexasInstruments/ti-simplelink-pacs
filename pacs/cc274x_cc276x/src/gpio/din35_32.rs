#[doc = "Register `DIN35_32` reader"]
pub type R = crate::R<Din35_32Spec>;
#[doc = "Data input from DIO32\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio32 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio32> for bool {
    #[inline(always)]
    fn from(variant: Dio32) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO32` reader - Data input from DIO32"]
pub type Dio32R = crate::BitReader<Dio32>;
impl Dio32R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio32 {
        match self.bits {
            true => Dio32::One,
            false => Dio32::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio32::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio32::Zero
    }
}
#[doc = "Data input from DIO33\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio33 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio33> for bool {
    #[inline(always)]
    fn from(variant: Dio33) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO33` reader - Data input from DIO33"]
pub type Dio33R = crate::BitReader<Dio33>;
impl Dio33R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio33 {
        match self.bits {
            true => Dio33::One,
            false => Dio33::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio33::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio33::Zero
    }
}
#[doc = "Data input from DIO34\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio34 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio34> for bool {
    #[inline(always)]
    fn from(variant: Dio34) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO34` reader - Data input from DIO34"]
pub type Dio34R = crate::BitReader<Dio34>;
impl Dio34R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio34 {
        match self.bits {
            true => Dio34::One,
            false => Dio34::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio34::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio34::Zero
    }
}
#[doc = "Data input from DIO35\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio35 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio35> for bool {
    #[inline(always)]
    fn from(variant: Dio35) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO35` reader - Data input from DIO35"]
pub type Dio35R = crate::BitReader<Dio35>;
impl Dio35R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio35 {
        match self.bits {
            true => Dio35::One,
            false => Dio35::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio35::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio35::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Data input from DIO32"]
    #[inline(always)]
    pub fn dio32(&self) -> Dio32R {
        Dio32R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data input from DIO33"]
    #[inline(always)]
    pub fn dio33(&self) -> Dio33R {
        Dio33R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data input from DIO34"]
    #[inline(always)]
    pub fn dio34(&self) -> Dio34R {
        Dio34R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data input from DIO35"]
    #[inline(always)]
    pub fn dio35(&self) -> Dio35R {
        Dio35R::new(((self.bits >> 24) & 1) != 0)
    }
}
#[doc = "Alias register for byte access to DIN63_32\\[35:32\\] bits.\n\nYou can [`read`](crate::Reg::read) this register and get [`din35_32::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Din35_32Spec;
impl crate::RegisterSpec for Din35_32Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`din35_32::R`](R) reader structure"]
impl crate::Readable for Din35_32Spec {}
#[doc = "`reset()` method sets DIN35_32 to value 0"]
impl crate::Resettable for Din35_32Spec {}
