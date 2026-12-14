#[doc = "Register `EVTCLR3` reader"]
pub type R = crate::R<Evtclr3Spec>;
#[doc = "Register `EVTCLR3` writer"]
pub type W = crate::W<Evtclr3Spec>;
#[doc = "Field `C1BEDPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1bedposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEDNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1bednegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEDANY` writer - Internal. Only to be used through TI provided API."]
pub type C1bedanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEEPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1beeposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEENEG` writer - Internal. Only to be used through TI provided API."]
pub type C1beenegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEEANY` writer - Internal. Only to be used through TI provided API."]
pub type C1beeanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEFPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1befposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEFNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1befnegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEFANY` writer - Internal. Only to be used through TI provided API."]
pub type C1befanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BECMBDEPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbdeposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BECMBDENEG` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbdenegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BECMBDEANY` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbdeanyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEGPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1begposW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEGNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1begnegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEGANY` writer - Internal. Only to be used through TI provided API."]
pub type C1beganyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `C1BEDLOADED` writer - Internal. Only to be used through TI provided API."]
pub type C1bedloadedW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedpos(&mut self) -> C1bedposW<'_, Evtclr3Spec> {
        C1bedposW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedneg(&mut self) -> C1bednegW<'_, Evtclr3Spec> {
        C1bednegW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedany(&mut self) -> C1bedanyW<'_, Evtclr3Spec> {
        C1bedanyW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beepos(&mut self) -> C1beeposW<'_, Evtclr3Spec> {
        C1beeposW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beeneg(&mut self) -> C1beenegW<'_, Evtclr3Spec> {
        C1beenegW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beeany(&mut self) -> C1beeanyW<'_, Evtclr3Spec> {
        C1beeanyW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befpos(&mut self) -> C1befposW<'_, Evtclr3Spec> {
        C1befposW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befneg(&mut self) -> C1befnegW<'_, Evtclr3Spec> {
        C1befnegW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1befany(&mut self) -> C1befanyW<'_, Evtclr3Spec> {
        C1befanyW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdepos(&mut self) -> C1becmbdeposW<'_, Evtclr3Spec> {
        C1becmbdeposW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdeneg(&mut self) -> C1becmbdenegW<'_, Evtclr3Spec> {
        C1becmbdenegW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbdeany(&mut self) -> C1becmbdeanyW<'_, Evtclr3Spec> {
        C1becmbdeanyW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begpos(&mut self) -> C1begposW<'_, Evtclr3Spec> {
        C1begposW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begneg(&mut self) -> C1begnegW<'_, Evtclr3Spec> {
        C1begnegW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1begany(&mut self) -> C1beganyW<'_, Evtclr3Spec> {
        C1beganyW::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bedloaded(&mut self) -> C1bedloadedW<'_, Evtclr3Spec> {
        C1bedloadedW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`evtclr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`evtclr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtclr3Spec;
impl crate::RegisterSpec for Evtclr3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtclr3::R`](R) reader structure"]
impl crate::Readable for Evtclr3Spec {}
#[doc = "`write(|w| ..)` method takes [`evtclr3::W`](W) writer structure"]
impl crate::Writable for Evtclr3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVTCLR3 to value 0"]
impl crate::Resettable for Evtclr3Spec {}
