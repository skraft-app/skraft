//! The tools' kit (docs/tools/kit.md): what the tools share, each piece written once, in its
//! owner (docs/decisions/0089-one-logic-one-owner.md). A tool takes its picking, boxes, planes,
//! options and node gestures from here; what two tools do alike moves here.

pub(in crate::tools) mod again;
pub(in crate::tools) mod body_ghost;
pub(in crate::tools) mod box_grips;
pub(in crate::tools) mod carried;
pub(in crate::tools) mod copying;
pub(in crate::tools) mod cut_plane;
pub(in crate::tools) mod face;
pub(in crate::tools) mod face_aim;
pub(in crate::tools) mod face_dots;
pub(crate) mod generator;
pub(in crate::tools) mod guides;
pub(crate) mod handle;
pub(in crate::tools) mod marquee;
pub(in crate::tools) mod node_tool;
pub(in crate::tools) mod parts_picked;
pub(in crate::tools) mod pick;
pub(in crate::tools) mod profile_grips;
pub(in crate::tools) mod protractor;
pub(in crate::tools) mod scope;
pub(in crate::tools) mod sweep;
pub(in crate::tools) mod taken;
pub(in crate::tools) mod total;
