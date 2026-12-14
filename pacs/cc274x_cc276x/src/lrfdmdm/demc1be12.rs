#[doc = "Register `DEMC1BE12` reader"]
pub type R = crate::R<Demc1be12Spec>;
#[doc = "Register `DEMC1BE12` writer"]
pub type W = crate::W<Demc1be12Spec>;
#[doc = "Field `THRESHOLDF` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdfR = crate::FieldReader;
#[doc = "Field `THRESHOLDF` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdfW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `THRESHOLDG` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdgR = crate::FieldReader;
#[doc = "Field `THRESHOLDG` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdgW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdf(&self) -> ThresholdfR {
        ThresholdfR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdg(&self) -> ThresholdgR {
        ThresholdgR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdf(&mut self) -> ThresholdfW<'_, Demc1be12Spec> {
        ThresholdfW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdg(&mut self) -> ThresholdgW<'_, Demc1be12Spec> {
        ThresholdgW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be12::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1be12::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be12Spec;
impl crate::RegisterSpec for Demc1be12Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be12::R`](R) reader structure"]
impl crate::Readable for Demc1be12Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1be12::W`](W) writer structure"]
impl crate::Writable for Demc1be12Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BE12 to value 0"]
impl crate::Resettable for Demc1be12Spec {}
