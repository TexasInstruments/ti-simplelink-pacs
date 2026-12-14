#[doc = "Register `DEMPHAC1_DEMPHAC0` reader"]
pub type R = crate::R<Demphac1Demphac0Spec>;
#[doc = "Register `DEMPHAC1_DEMPHAC0` writer"]
pub type W = crate::W<Demphac1Demphac0Spec>;
#[doc = "Field `REFA` reader - Internal. Only to be used through TI provided API."]
pub type RefaR = crate::FieldReader;
#[doc = "Field `REFA` writer - Internal. Only to be used through TI provided API."]
pub type RefaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `REFB` reader - Internal. Only to be used through TI provided API."]
pub type RefbR = crate::FieldReader;
#[doc = "Field `REFB` writer - Internal. Only to be used through TI provided API."]
pub type RefbW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `PHASEINCR` reader - Internal. Only to be used through TI provided API."]
pub type PhaseincrR = crate::FieldReader;
#[doc = "Field `PHASEINCR` writer - Internal. Only to be used through TI provided API."]
pub type PhaseincrW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `PHACSYMLEN` reader - Internal. Only to be used through TI provided API."]
pub type PhacsymlenR = crate::FieldReader;
#[doc = "Field `PHACSYMLEN` writer - Internal. Only to be used through TI provided API."]
pub type PhacsymlenW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `PHACTRLEN` reader - Internal. Only to be used through TI provided API."]
pub type PhactrlenR = crate::FieldReader;
#[doc = "Field `PHACTRLEN` writer - Internal. Only to be used through TI provided API."]
pub type PhactrlenW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refa(&self) -> RefaR {
        RefaR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refb(&self) -> RefbR {
        RefbR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phaseincr(&self) -> PhaseincrR {
        PhaseincrR::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bits 23:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phacsymlen(&self) -> PhacsymlenR {
        PhacsymlenR::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bits 26:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phactrlen(&self) -> PhactrlenR {
        PhactrlenR::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refa(&mut self) -> RefaW<'_, Demphac1Demphac0Spec> {
        RefaW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refb(&mut self) -> RefbW<'_, Demphac1Demphac0Spec> {
        RefbW::new(self, 8)
    }
    #[doc = "Bits 16:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phaseincr(&mut self) -> PhaseincrW<'_, Demphac1Demphac0Spec> {
        PhaseincrW::new(self, 16)
    }
    #[doc = "Bits 23:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phacsymlen(&mut self) -> PhacsymlenW<'_, Demphac1Demphac0Spec> {
        PhacsymlenW::new(self, 23)
    }
    #[doc = "Bits 26:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phactrlen(&mut self) -> PhactrlenW<'_, Demphac1Demphac0Spec> {
        PhactrlenW::new(self, 26)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac1_demphac0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac1_demphac0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac1Demphac0Spec;
impl crate::RegisterSpec for Demphac1Demphac0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac1_demphac0::R`](R) reader structure"]
impl crate::Readable for Demphac1Demphac0Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac1_demphac0::W`](W) writer structure"]
impl crate::Writable for Demphac1Demphac0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC1_DEMPHAC0 to value 0"]
impl crate::Resettable for Demphac1Demphac0Spec {}
