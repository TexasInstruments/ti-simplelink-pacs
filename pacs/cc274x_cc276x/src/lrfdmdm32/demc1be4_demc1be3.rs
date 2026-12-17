#[doc = "Register `DEMC1BE4_DEMC1BE3` reader"]
pub type R = crate::R<Demc1be4Demc1be3Spec>;
#[doc = "Field `CORRVALUEA` reader - Internal. Only to be used through TI provided API."]
pub type CorrvalueaR = crate::FieldReader<u16>;
#[doc = "Field `CORRVALUEB` reader - Internal. Only to be used through TI provided API."]
pub type CorrvaluebR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corrvaluea(&self) -> CorrvalueaR {
        CorrvalueaR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corrvalueb(&self) -> CorrvaluebR {
        CorrvaluebR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be4_demc1be3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be4Demc1be3Spec;
impl crate::RegisterSpec for Demc1be4Demc1be3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be4_demc1be3::R`](R) reader structure"]
impl crate::Readable for Demc1be4Demc1be3Spec {}
#[doc = "`reset()` method sets DEMC1BE4_DEMC1BE3 to value 0"]
impl crate::Resettable for Demc1be4Demc1be3Spec {}
