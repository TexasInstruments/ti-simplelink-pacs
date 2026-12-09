#[doc = "Register `DEMPHAC7_DEMPHAC6` reader"]
pub type R = crate::R<Demphac7Demphac6Spec>;
#[doc = "Register `DEMPHAC7_DEMPHAC6` writer"]
pub type W = crate::W<Demphac7Demphac6Spec>;
#[doc = "Field `TR4732` reader - Internal. Only to be used through TI provided API."]
pub type Tr4732R = crate::FieldReader<u16>;
#[doc = "Field `TR4732` writer - Internal. Only to be used through TI provided API."]
pub type Tr4732W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `TR6348` reader - Internal. Only to be used through TI provided API."]
pub type Tr6348R = crate::FieldReader<u16>;
#[doc = "Field `TR6348` writer - Internal. Only to be used through TI provided API."]
pub type Tr6348W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr4732(&self) -> Tr4732R {
        Tr4732R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr6348(&self) -> Tr6348R {
        Tr6348R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr4732(&mut self) -> Tr4732W<'_, Demphac7Demphac6Spec> {
        Tr4732W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr6348(&mut self) -> Tr6348W<'_, Demphac7Demphac6Spec> {
        Tr6348W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac7_demphac6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac7_demphac6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac7Demphac6Spec;
impl crate::RegisterSpec for Demphac7Demphac6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac7_demphac6::R`](R) reader structure"]
impl crate::Readable for Demphac7Demphac6Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac7_demphac6::W`](W) writer structure"]
impl crate::Writable for Demphac7Demphac6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC7_DEMPHAC6 to value 0"]
impl crate::Resettable for Demphac7Demphac6Spec {}
