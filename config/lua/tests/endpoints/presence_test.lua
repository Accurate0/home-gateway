local presence = test.load("endpoints/presence")

local function webhook(triggers)
	return { alarm = { name = "Anurag left", triggers = triggers }, timestamp = 1765900000000 }
end

local function stub(json_body)
	request = { body = json.encode(json_body), json = json_body }
	workflow = { set_mode = test.spy() }
end

return {
	["an exit trigger sets away"] = function()
		stub(webhook({ { key = "geofence_exit", device = "UniFi User" } }))

		test.eq(presence.protect(), { status = 200, body = { mode = "away" } })
		test.eq(workflow.set_mode.calls, { { "away" } })
	end,

	["an entry trigger sets home"] = function()
		stub(webhook({ { key = "geofence", value = "entry" } }))

		test.eq(presence.protect(), { status = 200, body = { mode = "home" } })
		test.eq(workflow.set_mode.calls, { { "home" } })
	end,

	["a trigger without a direction changes nothing"] = function()
		stub(webhook({ { key = "geofence", device = "UniFi User" } }))

		test.eq(presence.protect().status, 422)
		test.eq(workflow.set_mode.calls, {})
	end,

	["an empty body changes nothing"] = function()
		request = { json = nil }
		workflow = { set_mode = test.spy() }

		test.eq(presence.protect().status, 422)
		test.eq(workflow.set_mode.calls, {})
	end,
}
