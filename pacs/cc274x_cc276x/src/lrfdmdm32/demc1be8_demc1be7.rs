#[doc = "Register `DEMC1BE8_DEMC1BE7` reader"]
pub type R = crate::R<Demc1be8Demc1be7Spec>;
#[doc = "Field `DEMC1BE7_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Demc1be7ValR = crate::FieldReader;
#[doc = "Field `DEMC1BE8_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Demc1be8ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demc1be7_val(&self) -> Demc1be7ValR {
        Demc1be7ValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demc1be8_val(&self) -> Demc1be8ValR {
        Demc1be8ValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be8_demc1be7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be8Demc1be7Spec;
impl crate::RegisterSpec for Demc1be8Demc1be7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be8_demc1be7::R`](R) reader structure"]
impl crate::Readable for Demc1be8Demc1be7Spec {}
#[doc = "`reset()` method sets DEMC1BE8_DEMC1BE7 to value 0"]
impl crate::Resettable for Demc1be8Demc1be7Spec {}
