#[doc = "Register `DEMC1BE9` reader"]
pub type R = crate::R<Demc1be9Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be9::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be9Spec;
impl crate::RegisterSpec for Demc1be9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be9::R`](R) reader structure"]
impl crate::Readable for Demc1be9Spec {}
#[doc = "`reset()` method sets DEMC1BE9 to value 0"]
impl crate::Resettable for Demc1be9Spec {}
