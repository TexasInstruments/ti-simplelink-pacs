#[doc = "Register `DEMPHAC0` reader"]
pub type R = crate::R<Demphac0Spec>;
#[doc = "Register `DEMPHAC0` writer"]
pub type W = crate::W<Demphac0Spec>;
#[doc = "Field `REFA` reader - Internal. Only to be used through TI provided API."]
pub type RefaR = crate::FieldReader;
#[doc = "Field `REFA` writer - Internal. Only to be used through TI provided API."]
pub type RefaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `REFB` reader - Internal. Only to be used through TI provided API."]
pub type RefbR = crate::FieldReader;
#[doc = "Field `REFB` writer - Internal. Only to be used through TI provided API."]
pub type RefbW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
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
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refa(&mut self) -> RefaW<'_, Demphac0Spec> {
        RefaW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refb(&mut self) -> RefbW<'_, Demphac0Spec> {
        RefbW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac0Spec;
impl crate::RegisterSpec for Demphac0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac0::R`](R) reader structure"]
impl crate::Readable for Demphac0Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac0::W`](W) writer structure"]
impl crate::Writable for Demphac0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC0 to value 0"]
impl crate::Resettable for Demphac0Spec {}
