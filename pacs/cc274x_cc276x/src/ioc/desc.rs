#[doc = "Register `DESC` reader"]
pub type R = crate::R<DescSpec>;
#[doc = "Minor rev of the IP\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Minrev {
    #[doc = "15: Highest possible value"]
    Maximum = 15,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Minrev> for u8 {
    #[inline(always)]
    fn from(variant: Minrev) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Minrev {
    type Ux = u8;
}
impl crate::IsEnum for Minrev {}
#[doc = "Field `MINREV` reader - Minor rev of the IP"]
pub type MinrevR = crate::FieldReader<Minrev>;
impl MinrevR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Minrev> {
        match self.bits {
            15 => Some(Minrev::Maximum),
            0 => Some(Minrev::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Minrev::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Minrev::Minimum
    }
}
#[doc = "Major rev of the IP\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Majrev {
    #[doc = "15: Highest possible value"]
    Maximum = 15,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Majrev> for u8 {
    #[inline(always)]
    fn from(variant: Majrev) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Majrev {
    type Ux = u8;
}
impl crate::IsEnum for Majrev {}
#[doc = "Field `MAJREV` reader - Major rev of the IP"]
pub type MajrevR = crate::FieldReader<Majrev>;
impl MajrevR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Majrev> {
        match self.bits {
            15 => Some(Majrev::Maximum),
            0 => Some(Majrev::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Majrev::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Majrev::Minimum
    }
}
#[doc = "Instance Index within the device. This will be a parameter to the RTL for modules that can have multiple instances.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Instidx {
    #[doc = "15: Highest possible value"]
    Maximum = 15,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Instidx> for u8 {
    #[inline(always)]
    fn from(variant: Instidx) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Instidx {
    type Ux = u8;
}
impl crate::IsEnum for Instidx {}
#[doc = "Field `INSTIDX` reader - Instance Index within the device. This will be a parameter to the RTL for modules that can have multiple instances."]
pub type InstidxR = crate::FieldReader<Instidx>;
impl InstidxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Instidx> {
        match self.bits {
            15 => Some(Instidx::Maximum),
            0 => Some(Instidx::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Instidx::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Instidx::Minimum
    }
}
#[doc = "Standard IP registers offset. Value 0 indicates Standard IP registers are not present. Any other value between 1 to 15 indicates standard IP registers start from address offset 64 * STDIPOFF from base address.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stdipoff {
    #[doc = "15: Highest possible value"]
    Maximum = 15,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Stdipoff> for u8 {
    #[inline(always)]
    fn from(variant: Stdipoff) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Stdipoff {
    type Ux = u8;
}
impl crate::IsEnum for Stdipoff {}
#[doc = "Field `STDIPOFF` reader - Standard IP registers offset. Value 0 indicates Standard IP registers are not present. Any other value between 1 to 15 indicates standard IP registers start from address offset 64 * STDIPOFF from base address."]
pub type StdipoffR = crate::FieldReader<Stdipoff>;
impl StdipoffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Stdipoff> {
        match self.bits {
            15 => Some(Stdipoff::Maximum),
            0 => Some(Stdipoff::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Stdipoff::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Stdipoff::Minimum
    }
}
#[doc = "Module identification contains a unique peripheral identification number.\n\nValue on reset: 54336"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Modid {
    #[doc = "65535: Highest possible value"]
    Maximum = 65535,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Modid> for u16 {
    #[inline(always)]
    fn from(variant: Modid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Modid {
    type Ux = u16;
}
impl crate::IsEnum for Modid {}
#[doc = "Field `MODID` reader - Module identification contains a unique peripheral identification number."]
pub type ModidR = crate::FieldReader<Modid>;
impl ModidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Modid> {
        match self.bits {
            65535 => Some(Modid::Maximum),
            0 => Some(Modid::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Modid::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Modid::Minimum
    }
}
impl R {
    #[doc = "Bits 0:3 - Minor rev of the IP"]
    #[inline(always)]
    pub fn minrev(&self) -> MinrevR {
        MinrevR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Major rev of the IP"]
    #[inline(always)]
    pub fn majrev(&self) -> MajrevR {
        MajrevR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Instance Index within the device. This will be a parameter to the RTL for modules that can have multiple instances."]
    #[inline(always)]
    pub fn instidx(&self) -> InstidxR {
        InstidxR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Standard IP registers offset. Value 0 indicates Standard IP registers are not present. Any other value between 1 to 15 indicates standard IP registers start from address offset 64 * STDIPOFF from base address."]
    #[inline(always)]
    pub fn stdipoff(&self) -> StdipoffR {
        StdipoffR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Module identification contains a unique peripheral identification number."]
    #[inline(always)]
    pub fn modid(&self) -> ModidR {
        ModidR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "This register identifies the peripheral and its exact version.\n\nYou can [`read`](crate::Reg::read) this register and get [`desc::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescSpec;
impl crate::RegisterSpec for DescSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`desc::R`](R) reader structure"]
impl crate::Readable for DescSpec {}
#[doc = "`reset()` method sets DESC to value 0xd440_1010"]
impl crate::Resettable for DescSpec {
    const RESET_VALUE: u32 = 0xd440_1010;
}
