#[doc = "Register `CLKCFG1` reader"]
pub type R = crate::R<Clkcfg1Spec>;
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hsm {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Hsm> for bool {
    #[inline(always)]
    fn from(variant: Hsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HSM` reader - IP clock configuration"]
pub type HsmR = crate::BitReader<Hsm>;
impl HsmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hsm {
        match self.bits {
            true => Hsm::ClkEn,
            false => Hsm::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Hsm::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Hsm::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vce {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Vce> for bool {
    #[inline(always)]
    fn from(variant: Vce) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VCE` reader - IP clock configuration"]
pub type VceR = crate::BitReader<Vce>;
impl VceR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Vce {
        match self.bits {
            true => Vce::ClkEn,
            false => Vce::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Vce::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Vce::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan0 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Mcan0> for bool {
    #[inline(always)]
    fn from(variant: Mcan0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN0` reader - IP clock configuration"]
pub type Mcan0R = crate::BitReader<Mcan0>;
impl Mcan0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mcan0 {
        match self.bits {
            true => Mcan0::ClkEn,
            false => Mcan0::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Mcan0::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Mcan0::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan1 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Mcan1> for bool {
    #[inline(always)]
    fn from(variant: Mcan1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN1` reader - IP clock configuration"]
pub type Mcan1R = crate::BitReader<Mcan1>;
impl Mcan1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mcan1 {
        match self.bits {
            true => Mcan1::ClkEn,
            false => Mcan1::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Mcan1::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Mcan1::ClkDis
    }
}
impl R {
    #[doc = "Bit 4 - IP clock configuration"]
    #[inline(always)]
    pub fn hsm(&self) -> HsmR {
        HsmR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IP clock configuration"]
    #[inline(always)]
    pub fn vce(&self) -> VceR {
        VceR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IP clock configuration"]
    #[inline(always)]
    pub fn mcan0(&self) -> Mcan0R {
        Mcan0R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - IP clock configuration"]
    #[inline(always)]
    pub fn mcan1(&self) -> Mcan1R {
        Mcan1R::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "Clock Configuration Register 1. This register shows the IP clock configuration for the system. The configuration is updated through CLKENSET1 and CLKENCLR1.\n\nYou can [`read`](crate::Reg::read) this register and get [`clkcfg1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkcfg1Spec;
impl crate::RegisterSpec for Clkcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clkcfg1::R`](R) reader structure"]
impl crate::Readable for Clkcfg1Spec {}
#[doc = "`reset()` method sets CLKCFG1 to value 0"]
impl crate::Resettable for Clkcfg1Spec {}
