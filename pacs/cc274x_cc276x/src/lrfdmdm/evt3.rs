#[doc = "Register `EVT3` reader"]
pub type R = crate::R<Evt3Spec>;
#[doc = "Field `C1BEDPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1bedposR = crate::BitReader;
#[doc = "Field `C1BEDNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1bednegR = crate::BitReader;
#[doc = "Field `C1BEDANY` reader - Internal. Only to be used through TI provided API."]
pub type C1bedanyR = crate::BitReader;
#[doc = "Field `C1BEEPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1beeposR = crate::BitReader;
#[doc = "Field `C1BEENEG` reader - Internal. Only to be used through TI provided API."]
pub type C1beenegR = crate::BitReader;
#[doc = "Field `C1BEEANY` reader - Internal. Only to be used through TI provided API."]
pub type C1beeanyR = crate::BitReader;
#[doc = "Field `C1BEFPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1befposR = crate::BitReader;
#[doc = "Field `C1BEFNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1befnegR = crate::BitReader;
#[doc = "Field `C1BEFANY` reader - Internal. Only to be used through TI provided API."]
pub type C1befanyR = crate::BitReader;
#[doc = "Field `C1BECMBDEPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbdeposR = crate::BitReader;
#[doc = "Field `C1BECMBDENEG` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbdenegR = crate::BitReader;
#[doc = "Field `C1BECMBDEANY` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbdeanyR = crate::BitReader;
#[doc = "Field `C1BEGPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1begposR = crate::BitReader;
#[doc = "Field `C1BEGNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1begnegR = crate::BitReader;
#[doc = "Field `C1BEGANY` reader - Internal. Only to be used through TI provided API."]
pub type C1beganyR = crate::BitReader;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bedloaded {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bedloaded> for bool {
    #[inline(always)]
    fn from(variant: C1bedloaded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEDLOADED` reader - Internal. Only to be used through TI provided API."]
pub type C1bedloadedR = crate::BitReader<C1bedloaded>;
impl C1bedloadedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bedloaded {
        match self.bits {
            true => C1bedloaded::One,
            false => C1bedloaded::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1bedloaded::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1bedloaded::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedpos(&self) -> C1bedposR {
        C1bedposR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedneg(&self) -> C1bednegR {
        C1bednegR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedany(&self) -> C1bedanyR {
        C1bedanyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beepos(&self) -> C1beeposR {
        C1beeposR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beeneg(&self) -> C1beenegR {
        C1beenegR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beeany(&self) -> C1beeanyR {
        C1beeanyR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befpos(&self) -> C1befposR {
        C1befposR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befneg(&self) -> C1befnegR {
        C1befnegR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befany(&self) -> C1befanyR {
        C1befanyR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdepos(&self) -> C1becmbdeposR {
        C1becmbdeposR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdeneg(&self) -> C1becmbdenegR {
        C1becmbdenegR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdeany(&self) -> C1becmbdeanyR {
        C1becmbdeanyR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begpos(&self) -> C1begposR {
        C1begposR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begneg(&self) -> C1begnegR {
        C1begnegR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begany(&self) -> C1beganyR {
        C1beganyR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedloaded(&self) -> C1bedloadedR {
        C1bedloadedR::new(((self.bits >> 15) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`evt3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evt3Spec;
impl crate::RegisterSpec for Evt3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evt3::R`](R) reader structure"]
impl crate::Readable for Evt3Spec {}
#[doc = "`reset()` method sets EVT3 to value 0"]
impl crate::Resettable for Evt3Spec {}
