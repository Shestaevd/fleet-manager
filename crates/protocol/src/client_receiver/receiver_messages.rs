use fleet_model::RequestId;

pub trait ReceiverClientPackage {
    fn request_id(&self) -> RequestId;
}
