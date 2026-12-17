local presence = test.load("endpoints/presence")

local function geofence(key)
	return {
		alarm = {
			name = "Anurag left",
			sources = {},
			triggers = {
				{
					key = key or "admin_geolocation",
					value = "6b2394e600f00f03e4000412",
					device = "FAKE_MAC",
					eventId = "testEventId",
					timestamp = 1797497914660,
				},
			},
		},
		timestamp = 1797497914664,
	}
end

local function stub(direction, body)
	request = { query = { direction = direction }, body = json.encode(body), json = body }
	workflow = { set_mode = test.spy() }
end

return {
	["an exit sets away"] = function()
		stub("exit", geofence())

		test.eq(presence.protect(), { status = 200, body = { mode = "away" } })
		test.eq(workflow.set_mode.calls, { { "away" } })
	end,

	["an entry sets home"] = function()
		stub("entry", geofence())

		test.eq(presence.protect(), { status = 200, body = { mode = "home" } })
		test.eq(workflow.set_mode.calls, { { "home" } })
	end,

	["protect's arrival trigger sets home"] = function()
		stub("entry", geofence("admin_home"))

		test.eq(presence.protect(), { status = 200, body = { mode = "home" } })
		test.eq(workflow.set_mode.calls, { { "home" } })
	end,

	["an unknown direction changes nothing"] = function()
		stub("sideways", geofence())

		test.eq(presence.protect().status, 400)
		test.eq(workflow.set_mode.calls, {})
	end,

	["an alarm without a geofence trigger changes nothing"] = function()
		stub("exit", geofence("motion"))

		test.eq(presence.protect().status, 422)
		test.eq(workflow.set_mode.calls, {})
	end,

	["an empty body changes nothing"] = function()
		request = { query = { direction = "exit" } }
		workflow = { set_mode = test.spy() }

		test.eq(presence.protect().status, 422)
		test.eq(workflow.set_mode.calls, {})
	end,
}
