---@meta

---@alias HomeAssistantRole "battery"|"door"|"environment"|"light"|"presence"|"robot_vacuum"|"media_player"

---@class HomeAssistantEntity
---@field entity_id string
---@field state string
---@field attributes table<string, any>

---@class HomeAssistantModel
---@field roles HomeAssistantRole[]
---@field watchdog string?
---@field capabilities DeviceCapability[]?
---@field ranges DeviceRanges?
---@field encode DeviceEncoders?
---@field entities string[]?
---@field commands { robot_vacuum: RobotVacuumCommands }?
---@field decode fun(entity: HomeAssistantEntity): DeviceReading
