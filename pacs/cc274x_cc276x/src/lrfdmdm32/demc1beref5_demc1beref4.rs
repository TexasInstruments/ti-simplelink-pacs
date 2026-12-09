#[doc = "Register `DEMC1BEREF5_DEMC1BEREF4` reader"]
pub type R = crate::R<Demc1beref5Demc1beref4Spec>;
#[doc = "Register `DEMC1BEREF5_DEMC1BEREF4` writer"]
pub type W = crate::W<Demc1beref5Demc1beref4Spec>;
#[doc = "Field `CDR15C0` reader - Internal. Only to be used through TI provided API."]
pub type Cdr15c0R = crate::FieldReader<u16>;
#[doc = "Field `CDR15C0` writer - Internal. Only to be used through TI provided API."]
pub type Cdr15c0W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `CDR31C16` reader - Internal. Only to be used through TI provided API."]
pub type Cdr31c16R = crate::FieldReader<u16>;
#[doc = "Field `CDR31C16` writer - Internal. Only to be used through TI provided API."]
pub type Cdr31c16W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdr15c0(&self) -> Cdr15c0R {
        Cdr15c0R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdr31c16(&self) -> Cdr31c16R {
        Cdr31c16R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdr15c0(&mut self) -> Cdr15c0W<'_, Demc1beref5Demc1beref4Spec> {
        Cdr15c0W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdr31c16(&mut self) -> Cdr31c16W<'_, Demc1beref5Demc1beref4Spec> {
        Cdr31c16W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1beref5_demc1beref4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1beref5_demc1beref4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1beref5Demc1beref4Spec;
impl crate::RegisterSpec for Demc1beref5Demc1beref4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1beref5_demc1beref4::R`](R) reader structure"]
impl crate::Readable for Demc1beref5Demc1beref4Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1beref5_demc1beref4::W`](W) writer structure"]
impl crate::Writable for Demc1beref5Demc1beref4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BEREF5_DEMC1BEREF4 to value 0"]
impl crate::Resettable for Demc1beref5Demc1beref4Spec {}
