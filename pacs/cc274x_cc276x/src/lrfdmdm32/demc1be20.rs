#[doc = "Register `DEMC1BE20` reader"]
pub type R = crate::R<Demc1be20Spec>;
#[doc = "Field `CORRVALUEG` reader - Internal. Only to be used through TI provided API."]
pub type CorrvaluegR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corrvalueg(&self) -> CorrvaluegR {
        CorrvaluegR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be20::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be20Spec;
impl crate::RegisterSpec for Demc1be20Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be20::R`](R) reader structure"]
impl crate::Readable for Demc1be20Spec {}
#[doc = "`reset()` method sets DEMC1BE20 to value 0"]
impl crate::Resettable for Demc1be20Spec {}
