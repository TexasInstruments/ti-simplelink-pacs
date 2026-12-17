#[doc = "Register `DEMPHAC1` reader"]
pub type R = crate::R<Demphac1Spec>;
#[doc = "Register `DEMPHAC1` writer"]
pub type W = crate::W<Demphac1Spec>;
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
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phaseincr(&self) -> PhaseincrR {
        PhaseincrR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phacsymlen(&self) -> PhacsymlenR {
        PhacsymlenR::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bits 10:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phactrlen(&self) -> PhactrlenR {
        PhactrlenR::new(((self.bits >> 10) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phaseincr(&mut self) -> PhaseincrW<'_, Demphac1Spec> {
        PhaseincrW::new(self, 0)
    }
    #[doc = "Bits 7:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phacsymlen(&mut self) -> PhacsymlenW<'_, Demphac1Spec> {
        PhacsymlenW::new(self, 7)
    }
    #[doc = "Bits 10:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phactrlen(&mut self) -> PhactrlenW<'_, Demphac1Spec> {
        PhactrlenW::new(self, 10)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac1Spec;
impl crate::RegisterSpec for Demphac1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac1::R`](R) reader structure"]
impl crate::Readable for Demphac1Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac1::W`](W) writer structure"]
impl crate::Writable for Demphac1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC1 to value 0"]
impl crate::Resettable for Demphac1Spec {}
