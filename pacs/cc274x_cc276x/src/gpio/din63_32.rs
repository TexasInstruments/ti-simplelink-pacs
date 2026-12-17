#[doc = "Register `DIN63_32` reader"]
pub type R = crate::R<Din63_32Spec>;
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
#[doc = "Data input from DIO36\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio36 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio36> for bool {
    #[inline(always)]
    fn from(variant: Dio36) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO36` reader - Data input from DIO36"]
pub type Dio36R = crate::BitReader<Dio36>;
impl Dio36R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio36 {
        match self.bits {
            true => Dio36::One,
            false => Dio36::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio36::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio36::Zero
    }
}
#[doc = "Data input from DIO37\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio37 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio37> for bool {
    #[inline(always)]
    fn from(variant: Dio37) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO37` reader - Data input from DIO37"]
pub type Dio37R = crate::BitReader<Dio37>;
impl Dio37R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio37 {
        match self.bits {
            true => Dio37::One,
            false => Dio37::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio37::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio37::Zero
    }
}
#[doc = "Data input from DIO38\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio38 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio38> for bool {
    #[inline(always)]
    fn from(variant: Dio38) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO38` reader - Data input from DIO38"]
pub type Dio38R = crate::BitReader<Dio38>;
impl Dio38R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio38 {
        match self.bits {
            true => Dio38::One,
            false => Dio38::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio38::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio38::Zero
    }
}
#[doc = "Data input from DIO39\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio39 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio39> for bool {
    #[inline(always)]
    fn from(variant: Dio39) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO39` reader - Data input from DIO39"]
pub type Dio39R = crate::BitReader<Dio39>;
impl Dio39R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio39 {
        match self.bits {
            true => Dio39::One,
            false => Dio39::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio39::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio39::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Data input from DIO32"]
    #[inline(always)]
    pub fn dio32(&self) -> Dio32R {
        Dio32R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Data input from DIO33"]
    #[inline(always)]
    pub fn dio33(&self) -> Dio33R {
        Dio33R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Data input from DIO34"]
    #[inline(always)]
    pub fn dio34(&self) -> Dio34R {
        Dio34R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Data input from DIO35"]
    #[inline(always)]
    pub fn dio35(&self) -> Dio35R {
        Dio35R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Data input from DIO36"]
    #[inline(always)]
    pub fn dio36(&self) -> Dio36R {
        Dio36R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Data input from DIO37"]
    #[inline(always)]
    pub fn dio37(&self) -> Dio37R {
        Dio37R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Data input from DIO38"]
    #[inline(always)]
    pub fn dio38(&self) -> Dio38R {
        Dio38R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Data input from DIO39"]
    #[inline(always)]
    pub fn dio39(&self) -> Dio39R {
        Dio39R::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "Data input from DIO 63 to 32 pins.\n\nYou can [`read`](crate::Reg::read) this register and get [`din63_32::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Din63_32Spec;
impl crate::RegisterSpec for Din63_32Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`din63_32::R`](R) reader structure"]
impl crate::Readable for Din63_32Spec {}
#[doc = "`reset()` method sets DIN63_32 to value 0"]
impl crate::Resettable for Din63_32Spec {}
