#[doc = "Register `DEMC1BE6` reader"]
pub type R = crate::R<Demc1be6Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be6Spec;
impl crate::RegisterSpec for Demc1be6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be6::R`](R) reader structure"]
impl crate::Readable for Demc1be6Spec {}
#[doc = "`reset()` method sets DEMC1BE6 to value 0"]
impl crate::Resettable for Demc1be6Spec {}
