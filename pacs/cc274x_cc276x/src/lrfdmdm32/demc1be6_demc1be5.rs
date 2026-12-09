#[doc = "Register `DEMC1BE6_DEMC1BE5` reader"]
pub type R = crate::R<Demc1be6Demc1be5Spec>;
#[doc = "Field `CORRVALUEC` reader - Internal. Only to be used through TI provided API."]
pub type CorrvaluecR = crate::FieldReader<u16>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corrvaluec(&self) -> CorrvaluecR {
        CorrvaluecR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be6_demc1be5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be6Demc1be5Spec;
impl crate::RegisterSpec for Demc1be6Demc1be5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be6_demc1be5::R`](R) reader structure"]
impl crate::Readable for Demc1be6Demc1be5Spec {}
#[doc = "`reset()` method sets DEMC1BE6_DEMC1BE5 to value 0"]
impl crate::Resettable for Demc1be6Demc1be5Spec {}
