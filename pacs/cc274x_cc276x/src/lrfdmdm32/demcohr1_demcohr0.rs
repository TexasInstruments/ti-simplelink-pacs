#[doc = "Register `DEMCOHR1_DEMCOHR0` reader"]
pub type R = crate::R<Demcohr1Demcohr0Spec>;
#[doc = "Register `DEMCOHR1_DEMCOHR0` writer"]
pub type W = crate::W<Demcohr1Demcohr0Spec>;
#[doc = "Field `IIRGAIN` reader - Internal. Only to be used through TI provided API."]
pub type IirgainR = crate::FieldReader;
#[doc = "Field `IIRGAIN` writer - Internal. Only to be used through TI provided API."]
pub type IirgainW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `IIRBW` reader - Internal. Only to be used through TI provided API."]
pub type IirbwR = crate::FieldReader;
#[doc = "Field `IIRBW` writer - Internal. Only to be used through TI provided API."]
pub type IirbwW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `NCOLIMIT` reader - Internal. Only to be used through TI provided API."]
pub type NcolimitR = crate::FieldReader<u16>;
#[doc = "Field `NCOLIMIT` writer - Internal. Only to be used through TI provided API."]
pub type NcolimitW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `ALPHA` reader - Internal. Only to be used through TI provided API."]
pub type AlphaR = crate::FieldReader;
#[doc = "Field `ALPHA` writer - Internal. Only to be used through TI provided API."]
pub type AlphaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `BETA` reader - Internal. Only to be used through TI provided API."]
pub type BetaR = crate::FieldReader;
#[doc = "Field `BETA` writer - Internal. Only to be used through TI provided API."]
pub type BetaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirgain(&self) -> IirgainR {
        IirgainR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&self) -> IirbwR {
        IirbwR::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 5:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ncolimit(&self) -> NcolimitR {
        NcolimitR::new(((self.bits >> 5) & 0x01ff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&self) -> AlphaR {
        AlphaR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&self) -> BetaR {
        BetaR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirgain(&mut self) -> IirgainW<'_, Demcohr1Demcohr0Spec> {
        IirgainW::new(self, 0)
    }
    #[doc = "Bits 2:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&mut self) -> IirbwW<'_, Demcohr1Demcohr0Spec> {
        IirbwW::new(self, 2)
    }
    #[doc = "Bits 5:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ncolimit(&mut self) -> NcolimitW<'_, Demcohr1Demcohr0Spec> {
        NcolimitW::new(self, 5)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&mut self) -> AlphaW<'_, Demcohr1Demcohr0Spec> {
        AlphaW::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&mut self) -> BetaW<'_, Demcohr1Demcohr0Spec> {
        BetaW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr1_demcohr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr1_demcohr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr1Demcohr0Spec;
impl crate::RegisterSpec for Demcohr1Demcohr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr1_demcohr0::R`](R) reader structure"]
impl crate::Readable for Demcohr1Demcohr0Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr1_demcohr0::W`](W) writer structure"]
impl crate::Writable for Demcohr1Demcohr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR1_DEMCOHR0 to value 0"]
impl crate::Resettable for Demcohr1Demcohr0Spec {}
