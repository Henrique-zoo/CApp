//! Adaptação HTTP das operações de Centros Acadêmicos.
//!
//! O roteador acessa os handlers de catálogo, mandatos e consultas estudantis
//! por este módulo. Cada submódulo mantém as dependências do seu próprio fluxo.

mod catalog;
mod mandates;
mod poll_discussion;
mod polls;

pub(super) use catalog::{
    create_academic_center, creation_options, find_initial_members, get_active_academic_center,
    list_academic_centers,
};
pub use mandates::{
    add_mandate_member, conclude_active_mandate, configure_initial_mandate,
    disaffiliate_mandate_member, get_current_mandate, get_mandate_by_id, get_mandates_history,
    list_mandates, transition_mandate,
};
pub(crate) use mandates::{archive_role, create_role, management_options, update_role_capacity};
pub(crate) use poll_discussion::{list_discussion, post_discussion_message};
pub(crate) use polls::{close_poll, create_poll, get_poll, list_polls, vote_poll};
