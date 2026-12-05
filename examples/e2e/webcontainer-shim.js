const net = require("node:net");

// https://nodejs.org/api/net.html#netgetdefaultautoselectfamilyattempttimeout — Node's default is 250 ms.
if (!Number.isInteger(net.getDefaultAutoSelectFamilyAttemptTimeout())) {
  net.getDefaultAutoSelectFamilyAttemptTimeout = () => 250;
}
