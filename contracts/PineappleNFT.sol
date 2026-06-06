// SPDX-License-Identifier: AGPL-3.0
// Copyright (C) 2024-2026 WU, JINXIA (Rucia Woo). All rights reserved.
// Code: AGPL-3.0 | Creative content: CC BY-NC-SA 4.0
// Part of FIRE:// Protocol — https://github.com/naturejx-source/fawen-pineapple
pragma solidity ^0.8.27;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";

contract PineappleNFT is ERC721 {
    uint256 private _nextId = 1;

    mapping(uint256 => string) private _hashes;

    event PineappleMinted(address indexed to, uint256 indexed tokenId, string contentHash);

    constructor() ERC721("Pineapple Truth", "PINEAPPLE") {}

    function mint(string calldata contentHash) external returns (uint256) {
        uint256 id = _nextId++;
        _mint(msg.sender, id);
        _hashes[id] = contentHash;
        emit PineappleMinted(msg.sender, id, contentHash);
        return id;
    }

    function hashOf(uint256 tokenId) external view returns (string memory) {
        _requireOwned(tokenId);
        return _hashes[tokenId];
    }

    function totalMinted() external view returns (uint256) {
        return _nextId - 1;
    }
}
