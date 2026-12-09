#[doc = "Register `DIN39_36` reader"]
pub type R = crate::R<Din39_36Spec>;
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
    #[doc = "Bit 0 - Data input from DIO36"]
    #[inline(always)]
    pub fn dio36(&self) -> Dio36R {
        Dio36R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data input from DIO37"]
    #[inline(always)]
    pub fn dio37(&self) -> Dio37R {
        Dio37R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data input from DIO38"]
    #[inline(always)]
    pub fn dio38(&self) -> Dio38R {
        Dio38R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data input from DIO39"]
    #[inline(always)]
    pub fn dio39(&self) -> Dio39R {
        Dio39R::new(((self.bits >> 24) & 1) != 0)
    }
}
#[doc = "Alias register for byte access to DIN63_32\\[39:36\\] bits.\n\nYou can [`read`](crate::Reg::read) this register and get [`din39_36::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Din39_36Spec;
impl crate::RegisterSpec for Din39_36Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`din39_36::R`](R) reader structure"]
impl crate::Readable for Din39_36Spec {}
#[doc = "`reset()` method sets DIN39_36 to value 0"]
impl crate::Resettable for Din39_36Spec {}
