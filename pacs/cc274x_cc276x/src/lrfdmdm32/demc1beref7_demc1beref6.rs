#[doc = "Register `DEMC1BEREF7_DEMC1BEREF6` reader"]
pub type R = crate::R<Demc1beref7Demc1beref6Spec>;
#[doc = "Register `DEMC1BEREF7_DEMC1BEREF6` writer"]
pub type W = crate::W<Demc1beref7Demc1beref6Spec>;
#[doc = "Field `CER15C0` reader - Internal. Only to be used through TI provided API."]
pub type Cer15c0R = crate::FieldReader<u16>;
#[doc = "Field `CER15C0` writer - Internal. Only to be used through TI provided API."]
pub type Cer15c0W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `CER31C16` reader - Internal. Only to be used through TI provided API."]
pub type Cer31c16R = crate::FieldReader<u16>;
#[doc = "Field `CER31C16` writer - Internal. Only to be used through TI provided API."]
pub type Cer31c16W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cer15c0(&self) -> Cer15c0R {
        Cer15c0R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cer31c16(&self) -> Cer31c16R {
        Cer31c16R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cer15c0(&mut self) -> Cer15c0W<'_, Demc1beref7Demc1beref6Spec> {
        Cer15c0W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cer31c16(&mut self) -> Cer31c16W<'_, Demc1beref7Demc1beref6Spec> {
        Cer31c16W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1beref7_demc1beref6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1beref7_demc1beref6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1beref7Demc1beref6Spec;
impl crate::RegisterSpec for Demc1beref7Demc1beref6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1beref7_demc1beref6::R`](R) reader structure"]
impl crate::Readable for Demc1beref7Demc1beref6Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1beref7_demc1beref6::W`](W) writer structure"]
impl crate::Writable for Demc1beref7Demc1beref6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BEREF7_DEMC1BEREF6 to value 0"]
impl crate::Resettable for Demc1beref7Demc1beref6Spec {}
