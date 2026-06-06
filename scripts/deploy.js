const hre = require("hardhat");

async function main() {
  const factory = await hre.ethers.getContractFactory("PineappleNFT");
  const nft = await factory.deploy();
  await nft.waitForDeployment();
  const addr = await nft.getAddress();
  console.log("PineappleNFT deployed to:", addr);
}

main().catch((e) => { console.error(e); process.exit(1); });
