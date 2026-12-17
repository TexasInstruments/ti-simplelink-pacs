#[doc = "Register `DEMC1BE12_DEMC1BE11` reader"]
pub type R = crate::R<Demc1be12Demc1be11Spec>;
#[doc = "Register `DEMC1BE12_DEMC1BE11` writer"]
pub type W = crate::W<Demc1be12Demc1be11Spec>;
#[doc = "Field `THRESHOLDD` reader - Internal. Only to be used through TI provided API."]
pub type ThresholddR = crate::FieldReader;
#[doc = "Field `THRESHOLDD` writer - Internal. Only to be used through TI provided API."]
pub type ThresholddW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `THRESHOLDE` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdeR = crate::FieldReader;
#[doc = "Field `THRESHOLDE` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdeW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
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
    pub fn thresholdd(&self) -> ThresholddR {
        ThresholddR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholde(&self) -> ThresholdeR {
        ThresholdeR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdf(&self) -> ThresholdfR {
        ThresholdfR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdg(&self) -> ThresholdgR {
        ThresholdgR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdd(&mut self) -> ThresholddW<'_, Demc1be12Demc1be11Spec> {
        ThresholddW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholde(&mut self) -> ThresholdeW<'_, Demc1be12Demc1be11Spec> {
        ThresholdeW::new(self, 8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdf(&mut self) -> ThresholdfW<'_, Demc1be12Demc1be11Spec> {
        ThresholdfW::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdg(&mut self) -> ThresholdgW<'_, Demc1be12Demc1be11Spec> {
        ThresholdgW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be12_demc1be11::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1be12_demc1be11::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be12Demc1be11Spec;
impl crate::RegisterSpec for Demc1be12Demc1be11Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be12_demc1be11::R`](R) reader structure"]
impl crate::Readable for Demc1be12Demc1be11Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1be12_demc1be11::W`](W) writer structure"]
impl crate::Writable for Demc1be12Demc1be11Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BE12_DEMC1BE11 to value 0"]
impl crate::Resettable for Demc1be12Demc1be11Spec {}
