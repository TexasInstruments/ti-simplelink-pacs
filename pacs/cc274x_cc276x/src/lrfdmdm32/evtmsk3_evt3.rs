#[doc = "Register `EVTMSK3_EVT3` reader"]
pub type R = crate::R<Evtmsk3Evt3Spec>;
#[doc = "Field `EVT3_C1BEDPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1bedposR = crate::BitReader;
#[doc = "Field `EVT3_C1BEDNEG` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1bednegR = crate::BitReader;
#[doc = "Field `EVT3_C1BEDANY` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1bedanyR = crate::BitReader;
#[doc = "Field `EVT3_C1BEEPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1beeposR = crate::BitReader;
#[doc = "Field `EVT3_C1BEENEG` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1beenegR = crate::BitReader;
#[doc = "Field `EVT3_C1BEEANY` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1beeanyR = crate::BitReader;
#[doc = "Field `EVT3_C1BEFPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1befposR = crate::BitReader;
#[doc = "Field `EVT3_C1BEFNEG` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1befnegR = crate::BitReader;
#[doc = "Field `EVT3_C1BEFANY` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1befanyR = crate::BitReader;
#[doc = "Field `EVT3_C1BECMBDEPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1becmbdeposR = crate::BitReader;
#[doc = "Field `EVT3_C1BECMBDENEG` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1becmbdenegR = crate::BitReader;
#[doc = "Field `EVT3_C1BECMBDEANY` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1becmbdeanyR = crate::BitReader;
#[doc = "Field `EVT3_C1BEGPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1begposR = crate::BitReader;
#[doc = "Field `EVT3_C1BEGNEG` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1begnegR = crate::BitReader;
#[doc = "Field `EVT3_C1BEGANY` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1beganyR = crate::BitReader;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt3C1bedloaded {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt3C1bedloaded> for bool {
    #[inline(always)]
    fn from(variant: Evt3C1bedloaded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT3_C1BEDLOADED` reader - Internal. Only to be used through TI provided API."]
pub type Evt3C1bedloadedR = crate::BitReader<Evt3C1bedloaded>;
impl Evt3C1bedloadedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Evt3C1bedloaded {
        match self.bits {
            true => Evt3C1bedloaded::One,
            false => Evt3C1bedloaded::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Evt3C1bedloaded::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Evt3C1bedloaded::Zero
    }
}
#[doc = "Field `EVTMSK3_C1BEDPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1bedposR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEDNEG` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1bednegR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEDANY` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1bedanyR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEEPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1beeposR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEENEG` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1beenegR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEEANY` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1beeanyR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEFPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1befposR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEFNEG` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1befnegR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEFANY` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1befanyR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BECMBDEPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1becmbdeposR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BECMBDENEG` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1becmbdenegR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BECMBDEANY` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1becmbdeanyR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEGPOS` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1begposR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEGNEG` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1begnegR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEGANY` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1beganyR = crate::BitReader;
#[doc = "Field `EVTMSK3_C1BEDLOADED` reader - Internal. Only to be used through TI provided API."]
pub type Evtmsk3C1bedloadedR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1bedpos(&self) -> Evt3C1bedposR {
        Evt3C1bedposR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1bedneg(&self) -> Evt3C1bednegR {
        Evt3C1bednegR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1bedany(&self) -> Evt3C1bedanyR {
        Evt3C1bedanyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1beepos(&self) -> Evt3C1beeposR {
        Evt3C1beeposR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1beeneg(&self) -> Evt3C1beenegR {
        Evt3C1beenegR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1beeany(&self) -> Evt3C1beeanyR {
        Evt3C1beeanyR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1befpos(&self) -> Evt3C1befposR {
        Evt3C1befposR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1befneg(&self) -> Evt3C1befnegR {
        Evt3C1befnegR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1befany(&self) -> Evt3C1befanyR {
        Evt3C1befanyR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1becmbdepos(&self) -> Evt3C1becmbdeposR {
        Evt3C1becmbdeposR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1becmbdeneg(&self) -> Evt3C1becmbdenegR {
        Evt3C1becmbdenegR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1becmbdeany(&self) -> Evt3C1becmbdeanyR {
        Evt3C1becmbdeanyR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1begpos(&self) -> Evt3C1begposR {
        Evt3C1begposR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1begneg(&self) -> Evt3C1begnegR {
        Evt3C1begnegR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1begany(&self) -> Evt3C1beganyR {
        Evt3C1beganyR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt3_c1bedloaded(&self) -> Evt3C1bedloadedR {
        Evt3C1bedloadedR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1bedpos(&self) -> Evtmsk3C1bedposR {
        Evtmsk3C1bedposR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1bedneg(&self) -> Evtmsk3C1bednegR {
        Evtmsk3C1bednegR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1bedany(&self) -> Evtmsk3C1bedanyR {
        Evtmsk3C1bedanyR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1beepos(&self) -> Evtmsk3C1beeposR {
        Evtmsk3C1beeposR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1beeneg(&self) -> Evtmsk3C1beenegR {
        Evtmsk3C1beenegR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1beeany(&self) -> Evtmsk3C1beeanyR {
        Evtmsk3C1beeanyR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1befpos(&self) -> Evtmsk3C1befposR {
        Evtmsk3C1befposR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1befneg(&self) -> Evtmsk3C1befnegR {
        Evtmsk3C1befnegR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1befany(&self) -> Evtmsk3C1befanyR {
        Evtmsk3C1befanyR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1becmbdepos(&self) -> Evtmsk3C1becmbdeposR {
        Evtmsk3C1becmbdeposR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1becmbdeneg(&self) -> Evtmsk3C1becmbdenegR {
        Evtmsk3C1becmbdenegR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1becmbdeany(&self) -> Evtmsk3C1becmbdeanyR {
        Evtmsk3C1becmbdeanyR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1begpos(&self) -> Evtmsk3C1begposR {
        Evtmsk3C1begposR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1begneg(&self) -> Evtmsk3C1begnegR {
        Evtmsk3C1begnegR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1begany(&self) -> Evtmsk3C1beganyR {
        Evtmsk3C1beganyR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evtmsk3_c1bedloaded(&self) -> Evtmsk3C1bedloadedR {
        Evtmsk3C1bedloadedR::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`evtmsk3_evt3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtmsk3Evt3Spec;
impl crate::RegisterSpec for Evtmsk3Evt3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtmsk3_evt3::R`](R) reader structure"]
impl crate::Readable for Evtmsk3Evt3Spec {}
#[doc = "`reset()` method sets EVTMSK3_EVT3 to value 0"]
impl crate::Resettable for Evtmsk3Evt3Spec {}
