use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub enum JobError {
    #[error("job request not found")]
    JobNotFound,

    #[error("job offer not found")]
    OfferNotFound,

    #[error("invalid job status or transition")]
    InvalidStatusTransition,

    #[error("unauthorized operation")]
    Unauthorized,

    #[error("ya enviaste una oferta para este trabajo")]
    OfferAlreadySubmitted,

    #[error("la oferta no es válida: revisa el precio y el tiempo estimado")]
    InvalidOffer,

    /// Cerca's whole promise is "verified technicians", and `is_verified`
    /// was only ever a badge in the UI: an unverified account could bid,
    /// win, and be hired. Verification has to gate the action the badge
    /// vouches for, or it means nothing (GAP-05/GAP-20).
    #[error("necesitas completar tu verificación antes de ofertar o aceptar trabajos")]
    TechnicianNotVerified,

    /// A direct hire named a technician who cannot take it: no such
    /// profile, or one nobody has reviewed yet. Clients only ever see
    /// verified technicians, so this is a stale list or a forged id.
    #[error("este técnico no está disponible para recibir solicitudes")]
    TechnicianUnavailable,

    /// Project jobs are retired for the MVP: the teams they named were
    /// seed data with nobody behind them (vacios-mvp.md, MVP-04).
    #[error("los proyectos todavía no están disponibles")]
    ProjectsUnavailable,

    /// The job is for a trade the technician does not work in, or in a
    /// district they do not cover (MVP-03). The feed already hides it;
    /// this is the server refusing the offer anyway.
    #[error("este trabajo no es de tu especialidad o de los distritos que atiendes")]
    OutsideTechnicianArea,

    /// The technician withdrew from this auction once (MVP-09). Bidding
    /// again would let them win it back and leave again, holding the
    /// client's job hostage.
    #[error("te retiraste de este trabajo, así que ya no puedes volver a ofertar")]
    AlreadyWithdrew,

    /// Another request changed this job between our read and our write.
    ///
    /// Distinct from `InvalidStatusTransition` on purpose: the transition
    /// may have been perfectly legal when it was decided, and the caller's
    /// information is simply stale. That is retryable (re-read, re-decide),
    /// whereas an illegal transition is not.
    #[error("el trabajo cambió mientras lo actualizabas — vuelve a intentarlo")]
    ConcurrentModification,

    /// Every credit the technician has is already held by offers still
    /// waiting on open auctions (see `credits::Wallet`).
    #[error("no tienes créditos disponibles: compra un paquete para seguir ofertando")]
    InsufficientCredits,
    #[error("ya tienes demasiadas solicitudes abiertas; cierra o cancela alguna antes de crear otra")]
    TooManyOpenJobs,
    #[error("el pago no pudo completarse")]
    PaymentFailed,

    #[error("el proveedor de pagos no está disponible")]
    PaymentUnavailable,

    #[error("database error: {0}")]
    Repository(String),
}
