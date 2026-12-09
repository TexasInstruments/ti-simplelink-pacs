#[doc = "Register `EVTMSK3` reader"]
pub type R = crate::R<Evtmsk3Spec>;
#[doc = "Register `EVTMSK3` writer"]
pub type W = crate::W<Evtmsk3Spec>;
#[doc = "Field `C1BEDPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1bedposR = crate::BitReader;
#[doc = "Field `C1BEDPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1bedposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEDNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1bednegR = crate::BitReader;
#[doc = "Field `C1BEDNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1bednegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEDANY` reader - Internal. Only to be used through TI provided API."]
pub type C1bedanyR = crate::BitReader;
#[doc = "Field `C1BEDANY` writer - Internal. Only to be used through TI provided API."]
pub type C1bedanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEEPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1beeposR = crate::BitReader;
#[doc = "Field `C1BEEPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1beeposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEENEG` reader - Internal. Only to be used through TI provided API."]
pub type C1beenegR = crate::BitReader;
#[doc = "Field `C1BEENEG` writer - Internal. Only to be used through TI provided API."]
pub type C1beenegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEEANY` reader - Internal. Only to be used through TI provided API."]
pub type C1beeanyR = crate::BitReader;
#[doc = "Field `C1BEEANY` writer - Internal. Only to be used through TI provided API."]
pub type C1beeanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEFPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1befposR = crate::BitReader;
#[doc = "Field `C1BEFPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1befposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEFNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1befnegR = crate::BitReader;
#[doc = "Field `C1BEFNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1befnegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEFANY` reader - Internal. Only to be used through TI provided API."]
pub type C1befanyR = crate::BitReader;
#[doc = "Field `C1BEFANY` writer - Internal. Only to be used through TI provided API."]
pub type C1befanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BECMBDEPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbdeposR = crate::BitReader;
#[doc = "Field `C1BECMBDEPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbdeposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BECMBDENEG` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbdenegR = crate::BitReader;
#[doc = "Field `C1BECMBDENEG` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbdenegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BECMBDEANY` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbdeanyR = crate::BitReader;
#[doc = "Field `C1BECMBDEANY` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbdeanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEGPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1begposR = crate::BitReader;
#[doc = "Field `C1BEGPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1begposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEGNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1begnegR = crate::BitReader;
#[doc = "Field `C1BEGNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1begnegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEGANY` reader - Internal. Only to be used through TI provided API."]
pub type C1beganyR = crate::BitReader;
#[doc = "Field `C1BEGANY` writer - Internal. Only to be used through TI provided API."]
pub type C1beganyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEDLOADED` reader - Internal. Only to be used through TI provided API."]
pub type C1bedloadedR = crate::BitReader;
#[doc = "Field `C1BEDLOADED` writer - Internal. Only to be used through TI provided API."]
pub type C1bedloadedW<'a, REG> = crate::BitWriter<'a, REG>;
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
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedpos(&mut self) -> C1bedposW<'_, Evtmsk3Spec> {
        C1bedposW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedneg(&mut self) -> C1bednegW<'_, Evtmsk3Spec> {
        C1bednegW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedany(&mut self) -> C1bedanyW<'_, Evtmsk3Spec> {
        C1bedanyW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beepos(&mut self) -> C1beeposW<'_, Evtmsk3Spec> {
        C1beeposW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beeneg(&mut self) -> C1beenegW<'_, Evtmsk3Spec> {
        C1beenegW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beeany(&mut self) -> C1beeanyW<'_, Evtmsk3Spec> {
        C1beeanyW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befpos(&mut self) -> C1befposW<'_, Evtmsk3Spec> {
        C1befposW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befneg(&mut self) -> C1befnegW<'_, Evtmsk3Spec> {
        C1befnegW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befany(&mut self) -> C1befanyW<'_, Evtmsk3Spec> {
        C1befanyW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdepos(&mut self) -> C1becmbdeposW<'_, Evtmsk3Spec> {
        C1becmbdeposW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdeneg(&mut self) -> C1becmbdenegW<'_, Evtmsk3Spec> {
        C1becmbdenegW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdeany(&mut self) -> C1becmbdeanyW<'_, Evtmsk3Spec> {
        C1becmbdeanyW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begpos(&mut self) -> C1begposW<'_, Evtmsk3Spec> {
        C1begposW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begneg(&mut self) -> C1begnegW<'_, Evtmsk3Spec> {
        C1begnegW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begany(&mut self) -> C1beganyW<'_, Evtmsk3Spec> {
        C1beganyW::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedloaded(&mut self) -> C1bedloadedW<'_, Evtmsk3Spec> {
        C1bedloadedW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`evtmsk3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`evtmsk3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtmsk3Spec;
impl crate::RegisterSpec for Evtmsk3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtmsk3::R`](R) reader structure"]
impl crate::Readable for Evtmsk3Spec {}
#[doc = "`write(|w| ..)` method takes [`evtmsk3::W`](W) writer structure"]
impl crate::Writable for Evtmsk3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVTMSK3 to value 0"]
impl crate::Resettable for Evtmsk3Spec {}
